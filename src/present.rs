use crate::remote::{self, Action};
use anyhow::{Context, Result};
use image::DynamicImage;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use ratatui::crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Flex, Layout, Margin, Size};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::DefaultTerminal;
use ratatui_image::{picker::Picker, protocol::StatefulProtocol, Resize, StatefulImage};
use std::process::{Command, ExitStatus};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tui_big_text::{BigText, PixelSize};

#[derive(Default)]
struct Slide {
    title: String,
    text: String,
    images: Vec<DynamicImage>,
    video: Option<PathBuf>,
}

struct Page {
    title: String,
    text: String,
    images: Vec<StatefulProtocol>,
    video: Option<PathBuf>,
}

fn load(input: &Path) -> Result<Vec<Slide>> {
    let md = fs::read_to_string(input).with_context(|| format!("reading {}", input.display()))?;
    let base = input.parent().unwrap_or(Path::new("."));
    let mut slides = vec![Slide::default()];
    let (mut in_image, mut in_title) = (false, false);

    for event in Parser::new(&md) {
        let slide = slides.last_mut().unwrap();
        match event {
            Event::Rule => slides.push(Slide::default()),
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) => in_title = true,
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => {
                in_title = false;
                slide.title.push(' ');
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                in_image = true;
                let path = base.join(crate::images::percent_decode(&dest_url));
                let is_video = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(e.to_lowercase().as_str(), "mp4" | "mov" | "webm" | "mkv")
                });
                if is_video {
                    anyhow::ensure!(path.exists(), "video not found: {}", path.display());
                    slide.video = Some(path);
                } else {
                    let img = image::open(&path)
                        .with_context(|| format!("loading {}", path.display()))?;
                    slide.images.push(img);
                }
            }
            Event::End(TagEnd::Image) => in_image = false,
            Event::Text(t) | Event::Code(t) if !in_image => {
                if in_title {
                    slide.title.push_str(&t);
                } else {
                    slide.text.push_str(&t);
                }
            }
            Event::SoftBreak | Event::HardBreak => slide.text.push(' '),
            Event::End(TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::Item) => {
                slide.text.push('\n')
            }
            _ => {}
        }
    }
    Ok(slides)
}

// BigText doesn't wrap, so split the title between words
fn wrap(title: &str, max: usize) -> Vec<Line<'static>> {
    let mut lines: Vec<String> = Vec::new();
    for word in title.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= max => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines.into_iter().map(Line::from).collect()
}

fn build_pages(slides: &[Slide], picker: &Picker) -> Vec<Page> {
    slides
        .iter()
        .map(|s| Page {
            title: s.title.clone(),
            text: s.text.clone(),
            images: s
                .images
                .iter()
                .cloned()
                .map(|i| picker.new_resize_protocol(i))
                .collect(),
            video: s.video.clone(),
        })
        .collect()
}

/// Hand the terminal to mpv until the video ends (or you press q in mpv).
fn play(video: &Path) -> std::io::Result<ExitStatus> {
    Command::new("mpv")
        .args([
            "--profile=sw-fast",
            "--vo=kitty",
            "--vo-kitty-use-shm=yes",
            "--zimg-threads=2",
            "--really-quiet",
        ])
        .arg(video)
        .status()
}

fn show(
    terminal: &mut DefaultTerminal,
    slides: Vec<Slide>,
    rx: Receiver<Action>,
    url: &str,
) -> Result<()> {
    let picker = Picker::from_query_stdio()?;
    let mut pages = build_pages(&slides, &picker);
    let mut current: usize = 0;
    // let mut note = format!("Phone remote: {url}");
    let mut note = String::new();

    loop {
        terminal.draw(|frame| {
            let page = &mut pages[current];

            let [body, footer] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());
            let mut text = page.text.trim().to_string();
            if page.video.is_some() {
                text.push_str("\n\n▶  Press p to play video");
            }
            if !note.is_empty() {
                text.push_str(&format!("\n\n{note}"));
            }

            // Each big letter is 4 columns wide and 4 rows tall
            let title = wrap(&page.title, (body.width / 4 / 4) as usize);
            let title_height = title.len() as u16 * 4;
            let text_height = text.trim().lines().count() as u16;
            let rest = if page.images.is_empty() {
                Constraint::Length(0)
            } else {
                Constraint::Fill(1)
            };
            let [top, middle, bottom] = Layout::vertical([
                Constraint::Length(title_height),
                Constraint::Length(text_height),
                rest,
            ])
            .flex(Flex::Center)
            .spacing(1)
            .areas(body);

            let big = BigText::builder()
                .pixel_size(PixelSize::Quadrant)
                .centered()
                .lines(title)
                .build();
            frame.render_widget(big, top);
            frame.render_widget(
                Paragraph::new(text).centered().wrap(Wrap { trim: true }),
                middle,
            );

            frame.render_widget(
                Paragraph::new(format!("Phone remote: {url}"))
                    .centered()
                    .style(Style::new().fg(Color::DarkGray)),
                footer,
            );

            if !page.images.is_empty() {
                let columns =
                    Layout::horizontal(vec![Constraint::Fill(1); page.images.len()]).split(bottom);

                for (image, column) in page.images.iter_mut().zip(columns.iter()) {
                    let area = column.inner(Margin::new(2, 1));
                    let size =
                        image.size_for(Resize::Scale(None), Size::new(area.width, area.height));
                    let centered = area.centered(
                        Constraint::Length(size.width),
                        Constraint::Length(size.height),
                    );
                    frame.render_stateful_widget(
                        StatefulImage::default().resize(Resize::Scale(None)),
                        centered,
                        image,
                    );
                }
            }
        })?;
        let action = loop {
            if event::poll(Duration::from_millis(50))? {
                let key = event::read()?.as_key_event();
                break key.and_then(|key| match key.code {
                    KeyCode::Right | KeyCode::Char(' ') => Some(Action::Next),
                    KeyCode::Left => Some(Action::Prev),
                    KeyCode::Char('p') => Some(Action::Play),
                    KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
                    _ => None,
                });
            }
            if let Ok(action) = rx.try_recv() {
                break Some(action);
            }
        };

        note.clear();
        if action.is_some() {
            note.clear();
        }
        match action {
            Some(Action::Next) => current = (current + 1).min(pages.len() - 1),
            Some(Action::Prev) => current = current.saturating_sub(1),
            Some(Action::Play) => {
                if let Some(video) = pages[current].video.clone() {
                    ratatui::restore();
                    let result = play(&video);
                    *terminal = ratatui::init();
                    pages = build_pages(&slides, &picker);
                    while rx.try_recv().is_ok() {} //drop taps made during playback.
                    if let Err(e) = result {
                        note = format!("Could not run mpv ({e}). Install is: brew install mpv");
                    }
                }
            }
            Some(Action::Quit) => return Ok(()),
            None => {}
        }
    }
}

pub fn run(input: &Path) -> Result<()> {
    let slides = load(input)?;

    let token = std::env::var("REMOTE_TOKEN").unwrap_or_else(|_| {
        format!(
            "{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        )
    });
    let (tx, rx) = mpsc::channel();
    remote::serve(token.clone(), tx)?;
    let url = remote::url(&token);

    let mut terminal = ratatui::init();
    let result = show(&mut terminal, slides, rx, &url);
    ratatui::restore();
    result
}
