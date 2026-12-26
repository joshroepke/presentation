use anyhow::Result;
use std::sync::mpsc::Sender;
use tiny_http::{Header, Method, Response, Server};

#[derive(Clone, Copy)]
pub enum Action {
    Next,
    Prev,
    Play,
    Quit,
}

const PORT: u16 = 8080;

const PAGE: &str = r##"<!doctype html>
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Remote</title>
<style>
body{margin:0;height:100vh;display:grid;grid-template-columns:1fr 1fr;
grid-template-rows:3fr 1fr 1fr;gap:12px;padding:12px;box-sizing:border-box;
background:#111;font-family:system-ui,sans-serif}
button{font-size:2rem;border:0;border-radius:16px;background:#2a2f3a;color:#eee}
button:active{background:#4a5aa8}
.wide{grid-column:span 2}
</style>
<button onclick="s('prev')">&#9664; Prev</button>
<button onclick="s('next')">Next &#9654;</button>
<button class="wide" onclick="s('play')">&#9654; Play video</button>
<button class="wide" onclick="s('quit')">Quit</button>
<script>
const s = c => fetch(location.pathname.replace(/\/$/, '') + '/' + c, {method: 'POST'});
</script>"##;

/// Best gues at machines's address on the local network.
/// (Connecting a UDP socket sends no packets; it just picks a route.)

pub fn local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("8.8.8.8:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "localhost".into())
}

pub fn url(token: &str) -> String {
    let host = std::env::var("REMOTE_HOST").unwrap_or_else(|_| local_ip());
    format!("http://{host}:{PORT}/{token}")
}

pub fn serve(token: String, tx: Sender<Action>) -> Result<()> {
    let server = Server::http(("0.0.0.0", PORT))
        .map_err(|e| anyhow::anyhow!("could not start remote server on port {PORT}: {e}"))?;

    std::thread::spawn(move || {
        let base = format!("/{token}");
        for request in server.incoming_requests() {
            let path = request.url().trim_end_matches("/").to_string();
            let rest = path.strip_prefix(&base);

            let action = match (request.method(), rest) {
                (&Method::Post, Some("/next")) => Some(Action::Next),
                (&Method::Post, Some("/prev")) => Some(Action::Prev),
                (&Method::Post, Some("/play")) => Some(Action::Play),
                (&Method::Post, Some("/quit")) => Some(Action::Quit),
                _ => None,
            };
            let is_page = matches!((request.method(), rest), (&Method::Get, Some("")));

            let response = if let Some(action) = action {
                let _ = tx.send(action);
                Response::from_string("ok")
            } else if is_page {
                let header =
                    Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
                Response::from_string(PAGE).with_header(header)
            } else {
                Response::from_string("not found").with_status_code(404)
            };
            let _ = request.respond(response);
        }
    });
    Ok(())
}
