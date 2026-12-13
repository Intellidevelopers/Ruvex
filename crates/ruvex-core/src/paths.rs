use crate::{invalid, Result};
use std::path::{Component, Path};

/// Portable, relative paths only; reject Windows device names even on Unix.
pub fn safe_relative(value: &str) -> Result<()> {
    if value.is_empty() || value.contains(['\\', ':', '\0']) || value.chars().any(char::is_control)
    {
        return Err(invalid(
            "unsafe path: empty, control characters, backslash or colon",
        ));
    }
    for component in Path::new(value).components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_str().ok_or_else(|| invalid("path is not UTF-8"))?;
                let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
                if part.ends_with([' ', '.'])
                    || part.contains(['<', '>', '"', '|', '?', '*'])
                    || ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
                    || (stem.len() == 4
                        && (stem.starts_with("COM") || stem.starts_with("LPT"))
                        && stem.as_bytes()[3].is_ascii_digit())
                {
                    return Err(invalid("path contains a reserved or non-portable filename"));
                }
            }
            _ => return Err(invalid("path must be relative without traversal")),
        }
    }
    if value
        .split('/')
        .any(|p| p.is_empty() || p == "." || p == "..")
    {
        return Err(invalid("path contains an empty or traversal component"));
    }
    Ok(())
}
pub fn slug(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 80
        || !value.as_bytes()[0].is_ascii_lowercase()
        || !value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(invalid("name must start with a lowercase letter and contain only a-z, 0-9 or hyphens (max 80 characters)"));
    }
    safe_relative(value)
}
/// Check metadata obtained without following links.
pub fn is_link_or_reparse_point(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

pub fn reject_symlink(path: &Path) -> Result<()> {
    // macOS exposes its system temporary directories through root-owned aliases.
    // Validate the physical path, including every user-controlled descendant.
    #[cfg(target_os = "macos")]
    for (alias, physical) in [("/var", "/private/var"), ("/tmp", "/private/tmp")] {
        if let Ok(relative) = path.strip_prefix(alias) {
            if !relative.as_os_str().is_empty()
                && std::fs::canonicalize(alias).ok().as_deref() == Some(Path::new(physical))
            {
                return reject_symlink(&Path::new(physical).join(relative));
            }
        }
    }
    for ancestor in path.ancestors() {
        match std::fs::symlink_metadata(ancestor) {
            Ok(metadata) if is_link_or_reparse_point(&metadata) => {
                return Err(invalid("symlink paths are not allowed"))
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}
pub fn registry_url(value: &str) -> Result<url::Url> {
    let url = url::Url::parse(value).map_err(|_| invalid("invalid registry URL"))?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if (url.scheme() != "https" && !(url.scheme() == "http" && local))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid(
            "use HTTPS without credentials, query or fragment (HTTP allowed only on loopback)",
        ));
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traversal_and_devices() {
        for p in [
            "../x", "/x", "C:/x", "a\\b", "a/../b", "NUL.txt", "COM1", "x.", "a//b", "a/./b",
        ] {
            assert!(safe_relative(p).is_err(), "{p}");
        }
        assert!(safe_relative("src/main.rs").is_ok());
    }
    #[test]
    fn secure_urls() {
        assert!(registry_url("https://example.com").is_ok());
        assert!(registry_url("http://localhost:8080").is_ok());
        assert!(registry_url("http://example.com").is_err());
        assert!(registry_url("https://secret@example.com").is_err());
    }
    #[cfg(unix)]
    #[test]
    fn dangling_symlink_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let link = root.path().join("dangling");
        std::os::unix::fs::symlink(root.path().join("missing"), &link).unwrap();
        assert!(reject_symlink(&link).is_err());
    }
}
