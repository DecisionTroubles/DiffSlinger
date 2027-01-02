use sha2::{Digest, Sha256};
use tree_sitter::Node;

use crate::error::AppError;
use crate::services::index::types::{Language, ParsedFile};
use crate::services::index::{lang_go, lang_python, lang_rust, lang_ts};

pub fn parse_source(language: Language, source: &str) -> Result<ParsedFile, AppError> {
    match language {
        Language::TypeScript | Language::Tsx | Language::JavaScript => {
            lang_ts::parse(language, source)
        }
        Language::Rust => lang_rust::parse(source),
        Language::Python => lang_python::parse(source),
        Language::Go => lang_go::parse(source),
    }
}

pub fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

pub fn single_line_label(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in text.trim().chars() {
        if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
        if out.chars().count() >= max_chars {
            out.push('…');
            break;
        }
    }
    out
}

pub fn signature_before_body(node: Node<'_>, body: Option<Node<'_>>, source: &str) -> String {
    let start = node.start_byte();
    let end = body
        .map(|b| b.start_byte())
        .unwrap_or_else(|| node.end_byte())
        .min(source.len());
    if end <= start {
        return String::new();
    }
    single_line_label(
        source[start..end]
            .trim_end()
            .trim_end_matches('{')
            .trim_end(),
        140,
    )
}

pub fn hash_slice(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

pub fn start_line(node: Node<'_>) -> u32 {
    node.start_position().row as u32 + 1
}

pub fn end_line(node: Node<'_>) -> u32 {
    node.end_position().row as u32 + 1
}

pub fn unquote_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 {
        let first = trimmed.as_bytes()[0];
        let last = trimmed.as_bytes()[trimmed.len() - 1];
        if (first == b'"' && last == b'"')
            || (first == b'\'' && last == b'\'')
            || (first == b'`' && last == b'`')
        {
            return trimmed[1..trimmed.len() - 1].to_owned();
        }
    }
    trimmed.to_owned()
}
