use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub vault_path: PathBuf,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path = Self::path()?;

        if !path.exists() {
            let dir = path.parent().unwrap();
            anyhow::bail!(
                "no config found at {path}\n\nCreate it:\n  mkdir -p {dir}\n  echo 'vault_path = \"/path/to/vault\"' > {path}",
                path = path.display(),
                dir = dir.display(),
            );
        }

        let raw = std::fs::read_to_string(&path)?;
        let mut config: Self =
            toml::from_str(&raw).map_err(|e| anyhow::anyhow!("config parse error: {e}"))?;

        config.vault_path = expand_tilde(config.vault_path)?;

        anyhow::ensure!(
            config.vault_path.exists(),
            "vault_path '{}' does not exist",
            config.vault_path.display()
        );
        anyhow::ensure!(
            config.vault_path.is_dir(),
            "vault_path '{}' is not a directory",
            config.vault_path.display()
        );

        Ok(config)
    }

    pub fn path() -> anyhow::Result<PathBuf> {
        Ok(dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("cannot determine config directory"))?
            .join("day-note")
            .join("config.toml"))
    }
}

fn expand_tilde(path: PathBuf) -> anyhow::Result<PathBuf> {
    if let Ok(stripped) = path.strip_prefix("~") {
        let home =
            dirs::home_dir().ok_or_else(|| anyhow::anyhow!("cannot determine home directory"))?;
        Ok(home.join(stripped))
    } else {
        Ok(path)
    }
}
