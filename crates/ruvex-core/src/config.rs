use crate::{invalid, paths, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub onboarding_complete: bool,
    pub offline: bool,
    pub color: bool,
    pub animations: bool,
    pub default_template: String,
    pub template_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
    pub registries: BTreeMap<String, String>,
    pub update_url: Option<String>,
    pub templates: BTreeMap<String, Registration>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    pub path: PathBuf,
    pub source: Option<String>,
    pub reference: Option<String>,
    pub pinned: bool,
    pub revision: Option<String>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: 1,
            onboarding_complete: false,
            offline: false,
            color: true,
            animations: true,
            default_template: "rust-cli".into(),
            template_dir: None,
            cache_dir: None,
            registries: BTreeMap::new(),
            update_url: None,
            templates: BTreeMap::new(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Store {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}
impl Store {
    pub fn discover() -> Result<Self> {
        if let Some(home) = std::env::var_os("RUVEX_HOME") {
            let home = PathBuf::from(home);
            return Ok(Self {
                config_dir: home.clone(),
                data_dir: home.join("data"),
                cache_dir: home.join("cache"),
            });
        }
        let dirs = directories::ProjectDirs::from("", "", "ruvex")
            .ok_or_else(|| invalid("cannot find user directories; set RUVEX_HOME"))?;
        Ok(Self {
            config_dir: dirs.config_dir().into(),
            data_dir: dirs.data_dir().into(),
            cache_dir: dirs.cache_dir().into(),
        })
    }
    pub fn file(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }
    pub fn load(&self) -> Result<Config> {
        let path = self.file();
        paths::reject_symlink(&path)?;
        if !path.exists() {
            return Ok(Config::default());
        }
        if fs::metadata(&path)?.len() > 1024 * 1024 {
            return Err(invalid("configuration exceeds 1 MiB"));
        }
        let config: Config = toml::from_str(&fs::read_to_string(path)?)?;
        config.validate()?;
        Ok(config)
    }
    /// Lock, reload and atomically replace: concurrent preferences do not lose catalog updates.
    pub fn update(&self, change: impl FnOnce(&mut Config) -> Result<()>) -> Result<Config> {
        paths::reject_symlink(&self.config_dir)?;
        fs::create_dir_all(&self.config_dir)?;
        let lock_path = self.config_dir.join("config.lock");
        paths::reject_symlink(&lock_path)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)?;
        lock.lock_exclusive()?;
        let mut config = self.load()?;
        change(&mut config)?;
        config.validate()?;
        atomic_write(&self.file(), toml::to_string_pretty(&config)?.as_bytes())?;
        Ok(config)
    }
}
impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid(
                "unsupported configuration schema; back up config.toml before resetting",
            ));
        }
        paths::slug(&self.default_template)?;
        for directory in [&self.cache_dir, &self.template_dir].into_iter().flatten() {
            if !directory.is_absolute()
                || directory
                    .components()
                    .any(|part| part == std::path::Component::ParentDir)
            {
                return Err(invalid(
                    "configured directories must be absolute without parent traversal",
                ));
            }
            paths::reject_symlink(directory)?;
            match fs::metadata(directory) {
                Ok(metadata) if !metadata.is_dir() => {
                    return Err(invalid("configured directory points to a file"))
                }
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into())
                }
                _ => {}
            }
        }
        for (name, url) in &self.registries {
            paths::slug(name)?;
            paths::registry_url(url)?;
        }
        if let Some(url) = &self.update_url {
            paths::registry_url(url)?;
        }
        Ok(())
    }
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    paths::reject_symlink(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| invalid("missing parent directory"))?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_settings_reject_relative_paths_and_existing_files() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("not-a-directory");
        fs::write(&file, "existing").unwrap();
        for invalid_path in [
            PathBuf::from("relative"),
            file,
            temp.path().join("missing/../cache"),
        ] {
            let config = Config {
                cache_dir: Some(invalid_path),
                ..Config::default()
            };
            assert!(config.validate().is_err());
        }
        let config = Config {
            template_dir: Some(temp.path().join("snapshots")),
            ..Config::default()
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn migration_and_persistence() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store {
            config_dir: dir.path().into(),
            data_dir: dir.path().join("data"),
            cache_dir: dir.path().join("cache"),
        };
        fs::write(store.file(), "offline = true\n").unwrap();
        assert!(!store.load().unwrap().onboarding_complete);
        store
            .update(|c| {
                c.onboarding_complete = true;
                Ok(())
            })
            .unwrap();
        let loaded = store.load().unwrap();
        assert!(loaded.offline && loaded.onboarding_complete);
    }
}
