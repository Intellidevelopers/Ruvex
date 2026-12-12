//! Git templates are cloned into independent immutable snapshots. No hooks run.
use anyhow::{bail, Context, Result};
use command_group::CommandGroup;
use std::{
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub struct Snapshot {
    pub root: PathBuf,
    pub revision: String,
}

fn validate_snapshot(root: &Path) -> Result<()> {
    let mut total = 0u64;
    let mut entries = 0usize;
    for entry in walkdir::WalkDir::new(root)
        .follow_links(false)
        .min_depth(1)
        .into_iter()
        .filter_entry(|entry| entry.file_name() != ".git")
    {
        let entry = entry?;
        entries += 1;
        if entries > 10_000 {
            bail!("Git template contains too many entries");
        }
        let metadata = entry.metadata()?;
        if ruvex_core::paths::is_link_or_reparse_point(&metadata)
            || (!metadata.is_dir() && !metadata.is_file())
        {
            bail!("Git template contains a link or unsupported entry");
        }
        if metadata.is_file() {
            if metadata.len() > 16 * 1024 * 1024 {
                bail!("Git template file exceeds size limit");
            }
            total = total
                .checked_add(metadata.len())
                .context("Git template size overflow")?;
            if total > 128 * 1024 * 1024 {
                bail!("Git template exceeds size limit");
            }
        }
    }
    Ok(())
}

fn git(args: &[&std::ffi::OsStr], cwd: Option<&Path>) -> Result<String> {
    let mut output_file =
        tempfile::tempfile().context("cannot create temporary Git output file")?;
    let mut cmd = Command::new("git");
    cmd.arg("-c")
        .arg("core.hooksPath=")
        .arg("-c")
        .arg("protocol.ext.allow=never")
        .arg("-c")
        .arg("http.followRedirects=false")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::from(output_file.try_clone()?));
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    let mut child = cmd
        .group_spawn()
        .context("could not start Git; install Git and ensure it is on PATH")?;
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            child
                .kill()
                .context("could not stop timed-out Git process")?;
            child.wait()?;
            bail!("Git operation timed out; check network and credentials");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if !status.success() {
        bail!("Git operation failed; check the repository, revision and credentials");
    }
    output_file.seek(SeekFrom::Start(0))?;
    let mut output = Vec::new();
    output_file.take(4097).read_to_end(&mut output)?;
    if output.len() > 4096 {
        bail!("Git output exceeded the expected limit");
    }
    Ok(String::from_utf8(output)?.trim().to_owned())
}

pub fn validate_remote(remote: &str) -> Result<()> {
    let url = url::Url::parse(remote).context("Git source must be an HTTPS URL")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        bail!("Git source must be HTTPS without embedded credentials, query or fragment");
    }
    Ok(())
}

pub fn clone_snapshot(remote: &str, reference: Option<&str>, cache: &Path) -> Result<Snapshot> {
    validate_remote(remote)?;
    if let Some(r) = reference {
        if r.is_empty() || r.starts_with('-') || r.contains(['\0', '\n', '\r']) {
            bail!("invalid Git reference");
        }
    }
    ruvex_core::paths::reject_symlink(cache)?;
    std::fs::create_dir_all(cache)?;
    let staging = tempfile::Builder::new().prefix("git-").tempdir_in(cache)?;
    let root = staging.path().join("source");
    git(
        &[
            "clone".as_ref(),
            "--no-checkout".as_ref(),
            "--".as_ref(),
            remote.as_ref(),
            root.as_os_str(),
        ],
        None,
    )?;
    let revision = git(
        &[
            "rev-parse".as_ref(),
            "--verify".as_ref(),
            "--end-of-options".as_ref(),
            format!("{}^{{commit}}", reference.unwrap_or("HEAD")).as_ref(),
        ],
        Some(&root),
    )?;
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("Git returned an invalid revision");
    }
    git(
        &[
            "-c".as_ref(),
            "core.hooksPath=".as_ref(),
            "checkout".as_ref(),
            "--detach".as_ref(),
            revision.as_ref(),
            "--".as_ref(),
        ],
        Some(&root),
    )?;
    validate_snapshot(&root)?;
    ruvex_template::Manifest::load(&root)?;
    // Remove Git metadata so a generated project cannot inherit a repository or hooks.
    std::fs::remove_dir_all(root.join(".git"))?;
    let persistent = staging.keep();
    Ok(Snapshot {
        root: persistent.join("source"),
        revision,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unsafe_sources() {
        for value in [
            "file:///tmp/repo",
            "https://user:secret@example.com/repo",
            "http://example.com/repo",
            "ext::malicious",
        ] {
            assert!(validate_remote(value).is_err());
        }
        assert!(validate_remote("https://example.com/repo.git").is_ok());
    }
    #[test]
    fn local_git_version_command_is_bounded_and_non_interactive() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let output = git(&["--version".as_ref()], None).unwrap();
        assert!(output.starts_with("git version"));
    }
    #[test]
    fn rejects_oversized_checkout() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("large.bin");
        let file = std::fs::File::create(path).unwrap();
        file.set_len(16 * 1024 * 1024 + 1).unwrap();
        assert!(validate_snapshot(root.path()).is_err());
    }
}
