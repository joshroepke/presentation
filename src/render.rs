use create::images::{self, ImageMode};
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag};
use std::path::Path;

const CSS: &str = "body{max-width:}"
