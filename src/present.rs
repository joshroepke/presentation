use anyhow::{Context, Result};
use image::DynamicImage;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use ratatui::crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout, Margin, Size};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::DefaultTerminal;
use ratatui_image::{picker::Picker, Resize, StatefulImage};
use std::{fs, path::Path};

#[derive(Default)]
struct Slide {
    text: String,
    image: Option<DynamicImage>, // one image per slide for now
}

fn load(input: &Path) -> Result<Vec<Slide>> {
    let md = fs::read_to_string(input).with_context(|| format!("reading {}", input.display()))?;
    let base = input.parent().unwrap_or(Path::new("."));
    let mut slides = vec![Slide::default()];
    let mut in_image = false;

    for event in Parser::new(&md) {
        let slide = slides.last_mut().unwrap();
        match event {
            Event::Rule => slides.push(Slide::default()),
            Event::Start(Tag::Image { dest_url, .. }) => {
                in_image = true;
                let path = base.join(crate::images::percent_decode(&dest_url));
                let img =
                    image::open(&path).with_context(|| format!("loading {}", path.display()))?;
                slide.image = Some(img);
            }
            Event::End(TagEnd::Image) => in_image = false,
            Event::Text(t) | Event::Code(t) if !in_image => slide.text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => slide.text.push(' '),
            Event::End(TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::Item) => {
                slide.text.push('\n')
            }
            _ => {}
        }
    }
    Ok(slides)
}

fn show(terminal: &mut DefaultTerminal, slides: Vec<Slide>) -> Result<()> {
    let picker = Picker::from_query_stdio()?;
    let mut pages: Vec<_> = slides
        .into_iter()
        .map(|s| (s.text, s.image.map(|i| picker.new_resize_protocol(i))))
        .collect();
    let mut current = 0;

    loop {
        terminal.draw(|frame| {
            let (text, image) = &mut pages[current];
            let text = text.trim();
            let height = text.lines().count() as u16 + 1;
            let [top, bottom] = Layout::vertical([Constraint::Length(height), Constraint::Fill(1)])
                .areas(frame.area());

            frame.render_widget(
                Paragraph::new(text).centered().wrap(Wrap { trim: true }),
                top,
            );
            if let Some(image) = image {
                // The same bounding box on every slide
                let area = bottom.inner(Margin::new(4, 1));

                // How big the image will be once scaled into that box
                let size = image.size_for(Resize::Scale(None), Size::new(area.width, area.height));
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
        })?;

        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Right | KeyCode::Char(' ') => current = (current + 1).min(pages.len() - 1),
                KeyCode::Left => current = current.saturating_sub(1),
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                _ => {}
            }
        }
    }
}

pub fn run(input: &Path) -> Result<()> {
    let slides = load(input)?;
    let mut terminal = ratatui::init();
    let result = show(&mut terminal, slides);
    ratatui::restore();
    result
}
