use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fs;
use std::path::Path;

pub enum ImageMode {
    Embed,
    Link,
}
