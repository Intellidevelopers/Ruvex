//! Transactional generation from a local template directory.
use anyhow::{bail, Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

const MAX_FILE: u64 = 16 * 1024 * 1024;
const MAX_TOTAL: u64 = 128 * 1024 * 1024;
const MAX_ENTRIES: usize = 10_000;

fn patterns(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern)?);
    }
    Ok(builder.build()?)
}

/// Render into a sibling temporary directory and commit only if destination is absent.
/// Existing destinations are never overwritten.
pub fn generate(
    source: &Path,
    destination: &Path,
    values: &BTreeMap<String, Value>,
) -> Result<PathBuf> {
    generate_with_progress(source, destination, values, |_| {})
}

/// Report stage transitions without tying generation to a terminal implementation.
pub fn generate_with_progress(
    source: &Path,
    destination: &Path,
    values: &BTreeMap<String, Value>,
    progress: impl FnMut(&'static str),
) -> Result<PathBuf> {
    Ok(generate_with_options(source, destination, values, false, progress)?.destination)
}

pub struct GenerationResult {
    pub destination: PathBuf,
    /// Previous destination, retained for explicit manual recovery.
    pub backup: Option<PathBuf>,
}

pub fn generate_with_options(
    source: &Path,
    destination: &Path,
    values: &BTreeMap<String, Value>,
    force: bool,
    mut progress: impl FnMut(&'static str),
) -> Result<GenerationResult> {
    progress("Loading and validating template");
    ruvex_core::paths::reject_symlink(source)?;
    ruvex_core::paths::reject_symlink(destination)?;
    if destination.file_name().is_none() {
        bail!(
            "destination must name a project directory, not a filesystem root or current directory"
        );
    }
    let manifest = ruvex_template::Manifest::load(source)?;
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        bail!("destination parent does not exist: {}", parent.display());
    }
    if destination.exists() && !force {
        bail!(
            "destination already exists: {}; choose another name",
            destination.display()
        );
    }
    let excludes = patterns(&manifest.render.exclude)?;
    let binaries = patterns(&manifest.render.binary)?;
    let staging = tempfile::Builder::new()
        .prefix(".ruvex-")
        .tempdir_in(parent)?;
    let output = staging.path().join("project");
    fs::create_dir(&output)?;
    let mut total = 0u64;
    let mut rendered_total = 0u64;
    let mut count = 0usize;
    progress("Rendering project files in staging");
    for entry in WalkDir::new(source).follow_links(false).min_depth(1) {
        let entry = entry?;
        count += 1;
        if count > MAX_ENTRIES {
            bail!("template contains too many entries");
        }
        let relative = entry.path().strip_prefix(source)?;
        if ruvex_core::paths::is_link_or_reparse_point(&fs::symlink_metadata(entry.path())?) {
            bail!("template contains a symlink: {}", relative.display());
        }
        if relative == Path::new("ruvex.toml") || excludes.is_match(relative) {
            continue;
        }
        let path_text = relative
            .to_str()
            .context("template path is not UTF-8")?
            .replace('\\', "/");
        if manifest
            .render
            .include_when
            .get(&path_text)
            .is_some_and(|rule| values.get(&rule.variable) != Some(&rule.equals))
        {
            continue;
        }
        let rendered_path = ruvex_template::render(&path_text, values)?;
        ruvex_core::paths::safe_relative(&rendered_path)?;
        let target = output.join(rendered_path);
        if entry.file_type().is_dir() {
            fs::create_dir_all(target)?;
            continue;
        }
        if !entry.file_type().is_file() {
            bail!("unsupported template entry: {}", relative.display());
        }
        let size = entry.metadata()?.len();
        total = total.checked_add(size).context("template too large")?;
        if size > MAX_FILE || total > MAX_TOTAL {
            bail!("template exceeds generation size limit");
        }
        let mut bytes = Vec::new();
        fs::File::open(entry.path())?
            .take(MAX_FILE + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_FILE {
            bail!("template file exceeds generation size limit");
        }
        // Metadata can change between inspection and reading; count actual bytes as well.
        if bytes.len() as u64 > size {
            total = total
                .checked_add(bytes.len() as u64 - size)
                .context("template too large")?;
            if total > MAX_TOTAL {
                bail!("template exceeds generation size limit");
            }
        }
        let rendered = if binaries.is_match(relative) || std::str::from_utf8(&bytes).is_err() {
            bytes
        } else {
            ruvex_template::render(std::str::from_utf8(&bytes)?, values)?.into_bytes()
        };
        rendered_total = rendered_total
            .checked_add(rendered.len() as u64)
            .context("rendered output too large")?;
        if rendered.len() as u64 > MAX_FILE || rendered_total > MAX_TOTAL {
            bail!("rendered output exceeds generation size limit");
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        use std::io::Write;
        options
            .open(&target)
            .with_context(|| format!("duplicate or unsafe output path: {}", target.display()))?
            .write_all(&rendered)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = entry.metadata()?.permissions().mode() & 0o777;
            fs::set_permissions(&target, fs::Permissions::from_mode(mode))?;
        }
    }
    progress("Validating generated output");
    let mut generated_files = 0usize;
    let mut generated_bytes = 0u64;
    for entry in WalkDir::new(&output).follow_links(false).min_depth(1) {
        let entry = entry.context("could not validate generated output")?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if ruvex_core::paths::is_link_or_reparse_point(&metadata)
            || (!metadata.is_dir() && !metadata.is_file())
        {
            bail!("generated output contains an unsupported entry");
        }
        if metadata.is_file() {
            generated_files += 1;
            generated_bytes = generated_bytes
                .checked_add(metadata.len())
                .context("generated output size overflow")?;
            if metadata.len() > MAX_FILE || generated_bytes > MAX_TOTAL {
                bail!("generated output exceeds size limits");
            }
        }
    }
    if generated_files == 0 {
        bail!("template generated no files");
    }
    progress("Committing project directory");
    let backup = if force && destination.exists() {
        if !fs::symlink_metadata(destination)?.is_dir() {
            bail!("--force only replaces a directory; files and symlinks are refused");
        }
        let backup_dir = tempfile::Builder::new()
            .prefix(".ruvex-backup-")
            .tempdir_in(parent)?;
        let backup_dir = backup_dir.keep();
        let saved = backup_dir.join("original");
        if let Err(error) = commit_noreplace(destination, &saved) {
            let _ = fs::remove_dir(&backup_dir);
            return Err(error).context("could not move existing destination to backup");
        }
        Some(saved)
    } else {
        None
    };
    if let Err(error) = commit_noreplace(&output, destination) {
        if let Some(ref saved) = backup {
            match commit_noreplace(saved, destination) {
                Ok(()) => { if let Some(dir) = saved.parent() { let _ = fs::remove_dir(dir); } return Err(error).context("could not commit project; original destination restored"); }
                Err(restore) => bail!("could not commit project ({error}); automatic restore failed ({restore}); original is preserved at {}", saved.display()),
            }
        }
        return Err(error)
            .context("could not commit generated project; destination may already exist");
    }
    Ok(GenerationResult {
        destination: destination.to_path_buf(),
        backup,
    })
}

#[cfg(target_os = "windows")]
fn commit_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    // MoveFileW fails if the destination already exists, including empty directories.
    let result =
        unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(from.as_ptr(), to.as_ptr()) };
    if result != 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn commit_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    let result = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(target_os = "macos")]
fn commit_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    let result = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "android",
    target_os = "macos"
)))]
fn commit_noreplace(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "atomic no-replace commit is not supported on this platform",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    const MANIFEST: &str = "manifest_version = 1\n[template]\nid = 'sample'\nname = 'Sample'\ndescription = 'A test template'\nversion = '1.0.0'\nlanguage = 'Rust'\n";
    #[test]
    fn commit_never_replaces_existing_directory() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let destination = root.path().join("destination");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&destination).unwrap();
        assert!(commit_noreplace(&source, &destination).is_err());
        assert!(source.is_dir());
        assert!(destination.is_dir());
    }

    #[test]
    fn renders_files_and_preserves_existing_destination() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("hello.txt"), "Hello {{ project_name }}").unwrap();
        let values = BTreeMap::from([("project_name".to_string(), Value::String("demo".into()))]);
        let dest = root.path().join("demo");
        generate(&source, &dest, &values).unwrap();
        assert_eq!(
            fs::read_to_string(dest.join("hello.txt")).unwrap(),
            "Hello demo"
        );
        assert!(!dest.join("ruvex.toml").exists());
        assert!(generate(&source, &dest, &values).is_err());
        assert_eq!(
            fs::read_to_string(dest.join("hello.txt")).unwrap(),
            "Hello demo"
        );
    }

    #[test]
    fn rendering_failure_does_not_create_project() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("bad.txt"), "{{ missing }}").unwrap();
        let dest = root.path().join("demo");
        assert!(generate(&source, &dest, &BTreeMap::new()).is_err());
        assert!(!dest.exists());
    }

    #[test]
    fn generated_path_traversal_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("{{ escape }}"), "payload").unwrap();
        let values = BTreeMap::from([("escape".to_string(), Value::String("../outside".into()))]);
        assert!(generate(&source, &root.path().join("demo"), &values).is_err());
        assert!(!root.path().join("outside").exists());
    }

    #[test]
    fn binary_content_is_preserved() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        let bytes = [0, 255, 128, 42];
        fs::write(source.join("asset.bin"), bytes).unwrap();
        let dest = root.path().join("demo");
        generate(&source, &dest, &BTreeMap::new()).unwrap();
        assert_eq!(fs::read(dest.join("asset.bin")).unwrap(), bytes);
    }

    #[test]
    fn excludes_are_not_generated() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(
            source.join("ruvex.toml"),
            format!("{MANIFEST}\n[render]\nexclude = ['secret.txt']\n"),
        )
        .unwrap();
        fs::write(source.join("secret.txt"), "not included").unwrap();
        fs::write(source.join("public.txt"), "included").unwrap();
        let dest = root.path().join("demo");
        generate(&source, &dest, &BTreeMap::new()).unwrap();
        assert!(!dest.join("secret.txt").exists());
        assert!(dest.join("public.txt").exists());
    }

    #[test]
    fn progress_reports_real_generation_stages() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("file.txt"), "hello").unwrap();
        let mut stages = Vec::new();
        generate_with_progress(
            &source,
            &root.path().join("project"),
            &BTreeMap::new(),
            |stage| stages.push(stage),
        )
        .unwrap();
        assert_eq!(
            stages,
            [
                "Loading and validating template",
                "Rendering project files in staging",
                "Validating generated output",
                "Committing project directory"
            ]
        );
    }

    #[test]
    fn force_preserves_original_directory_in_backup() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        let dest = root.path().join("project");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("new.txt"), "new").unwrap();
        fs::write(dest.join("old.txt"), "original").unwrap();
        let result = generate_with_options(&source, &dest, &BTreeMap::new(), true, |_| {}).unwrap();
        assert_eq!(fs::read_to_string(dest.join("new.txt")).unwrap(), "new");
        assert_eq!(
            fs::read_to_string(result.backup.unwrap().join("old.txt")).unwrap(),
            "original"
        );
    }
    #[test]
    fn force_render_failure_leaves_original_untouched() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("template");
        let dest = root.path().join("project");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(source.join("ruvex.toml"), MANIFEST).unwrap();
        fs::write(source.join("bad.txt"), "{{ missing }}").unwrap();
        fs::write(dest.join("old.txt"), "original").unwrap();
        assert!(generate_with_options(&source, &dest, &BTreeMap::new(), true, |_| {}).is_err());
        assert_eq!(
            fs::read_to_string(dest.join("old.txt")).unwrap(),
            "original"
        );
    }
}
