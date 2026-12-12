use anyhow::{bail, Context, Result};
use std::{fs, path::PathBuf};

pub async fn install(base: &str, current: &semver::Version) -> Result<(semver::Version, PathBuf)> {
    let key = std::env::var("RUVEX_RELEASE_PUBLIC_KEY")
        .context("set RUVEX_RELEASE_PUBLIC_KEY to the trusted Ed25519 public key")?;
    let envelope = ruvex_registry::public_get(base, "latest.signed.json", None).await?;
    let artifact = ruvex_registry::provenance::verify(envelope, &key)?;
    let abi = if cfg!(target_env = "msvc") {
        "msvc"
    } else if cfg!(target_env = "gnu") {
        "gnu"
    } else if cfg!(target_env = "musl") {
        "musl"
    } else {
        "native"
    };
    let target = format!("{}-{}-{abi}", std::env::consts::OS, std::env::consts::ARCH);
    if artifact.purpose != "ruvex-release-v1"
        || artifact.identity != "ruvex"
        || artifact.target != target
    {
        bail!("signed release does not match this Ruvex installation ({target})");
    }
    let version = semver::Version::parse(&artifact.version)?;
    if &version <= current {
        bail!("signed release must be newer than {current}");
    }
    let executable = std::env::current_exe()?;
    ruvex_core::paths::reject_symlink(&executable)?;
    let parent = executable
        .parent()
        .context("cannot locate installation directory")?;
    let staging = tempfile::Builder::new()
        .prefix(".ruvex-update-")
        .tempdir_in(parent)?;
    let replacement = staging.path().join("replacement");
    ruvex_registry::download_signed_release(&artifact.url, &artifact.sha256, &replacement).await?;
    fs::set_permissions(&replacement, fs::metadata(&executable)?.permissions())?;
    let backup_dir = parent.join(".ruvex-previous");
    fs::create_dir(&backup_dir).context("cannot reserve backup directory; move an existing .ruvex-previous directory before updating")?;
    let backup = backup_dir.join(executable.file_name().context("missing executable name")?);
    let result = replace(&executable, &replacement, &backup);
    if result.is_err() && !backup.exists() {
        let _ = fs::remove_dir(&backup_dir);
    }
    result?;
    Ok((version, backup))
}

#[cfg(not(windows))]
fn replace(
    executable: &std::path::Path,
    replacement: &std::path::Path,
    backup: &std::path::Path,
) -> Result<()> {
    fs::hard_link(&executable, &backup).context("cannot preserve prior executable")?;
    fs::rename(replacement, executable).with_context(|| {
        format!(
            "could not replace executable; prior version retained at {}",
            backup.display()
        )
    })
}

#[cfg(windows)]
fn replace(
    executable: &std::path::Path,
    replacement: &std::path::Path,
    backup: &std::path::Path,
) -> Result<()> {
    // Windows permits renaming a running image, but replacing it in place can fail.
    fs::rename(executable, backup).context("cannot move running executable to its backup")?;
    if let Err(error) = fs::rename(replacement, executable) {
        if let Err(restore_error) = fs::rename(backup, executable) {
            bail!("installation failed ({error}); restore failed ({restore_error}); previous executable is at {}", backup.display());
        }
        return Err(error).context("installation failed; previous executable restored");
    }
    Ok(())
}
