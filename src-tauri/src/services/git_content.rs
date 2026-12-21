use crate::domain::repository::PreviewKind;
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;
use crate::services::temporary_directory::TemporaryDirectory;
use std::{
    fs,
    io::{self, Read},
    path::Path,
    process::Stdio,
};

pub const TEXT_LIMIT: usize = 1_000_000;

pub enum Content {
    Absent,
    Text { value: String, utf16: bool },
    Unavailable(PreviewKind),
}

impl Content {
    pub fn decode(bytes: Vec<u8>) -> Self {
        let utf16 = bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]);
        if !utf16 && bytes.contains(&0) {
            return Self::Unavailable(PreviewKind::Binary);
        }
        match decode_text(bytes) {
            Some(value) => Self::Text { value, utf16 },
            None => Self::Unavailable(PreviewKind::UnsupportedEncoding),
        }
    }

    pub fn text(&self) -> &str {
        match self {
            Self::Text { value, .. } => value,
            _ => "",
        }
    }

    pub fn into_text(self) -> Option<String> {
        match self {
            Self::Text { value, .. } => Some(value),
            _ => None,
        }
    }
}

pub fn content_at(repository: &Path, reference: &str, relative: &str) -> Result<Content, AppError> {
    let mut child = hidden_command("git")
        .args(["cat-file", "blob", &format!("{reference}:{relative}")])
        .current_dir(repository)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .expect("piped Git output")
        .take(TEXT_LIMIT as u64 + 1)
        .read_to_end(&mut bytes);
    if bytes.len() > TEXT_LIMIT || read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    read?;
    if bytes.len() > TEXT_LIMIT {
        return Ok(Content::Unavailable(PreviewKind::TooLarge));
    }
    Ok(if status.success() {
        Content::decode(bytes)
    } else {
        Content::Absent
    })
}

pub fn worktree_content(repository: &Path, relative: &str) -> Result<Content, AppError> {
    let file = repository.join(relative);
    let metadata = match fs::symlink_metadata(&file) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Content::Absent),
        Err(err) => return Err(err.into()),
    };
    if metadata.len() > TEXT_LIMIT as u64 {
        return Ok(Content::Unavailable(PreviewKind::TooLarge));
    }
    if !metadata.is_file() && !metadata.is_symlink() {
        return Ok(Content::Absent);
    }
    match read_worktree(repository, relative) {
        Ok(bytes) => Ok(Content::decode(bytes)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Content::Absent),
        Err(err) => Err(err.into()),
    }
}

pub fn read_worktree(repository: &Path, relative: &str) -> io::Result<Vec<u8>> {
    let file = repository.join(relative);
    let parent = file
        .parent()
        .ok_or(io::ErrorKind::InvalidInput)?
        .canonicalize()?;
    if !parent.starts_with(repository.canonicalize()?) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let metadata = fs::symlink_metadata(&file)?;
    if metadata.is_symlink() {
        return Ok(fs::read_link(file)?
            .as_os_str()
            .as_encoded_bytes()
            .to_owned());
    }
    if !metadata.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    fs::read(file)
}

pub fn decode_text(bytes: Vec<u8>) -> Option<String> {
    let text = if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        if bytes.len() % 2 != 0 {
            return None;
        }
        let little_endian = bytes[0] == 0xff;
        let units = bytes[2..].chunks_exact(2).map(|pair| {
            if little_endian {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        });
        char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .ok()?
    } else {
        String::from_utf8(bytes).ok()?
    };
    (!text.contains('\0')).then_some(text)
}

/// Git's binary detection runs before decoding UTF-16. Compare the decoded sides with
/// Git's regular line matcher so context settings and hunk coordinates stay identical.
pub fn decoded_patch(old: &str, new: &str, context: &str) -> Result<String, AppError> {
    let temporary = TemporaryDirectory::create()?;
    let directory = &temporary.0;
    fs::write(directory.join("old"), old)?;
    fs::write(directory.join("new"), new)?;
    let output = hidden_command("git")
        .args([
            "-c",
            "core.autocrlf=false",
            "diff",
            "--no-index",
            "--text",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            context,
            "--",
            "old",
            "new",
        ])
        .current_dir(directory)
        .output()?;
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(AppError::Git(
            String::from_utf8_lossy(&output.stderr).trim().into(),
        ));
    }
    let patch = String::from_utf8(output.stdout)
        .map_err(|_| AppError::Git("invalid decoded patch".into()))?;
    Ok(patch
        .find("\n@@ ")
        .map(|pos| patch[pos + 1..].to_owned())
        .unwrap_or_default())
}
