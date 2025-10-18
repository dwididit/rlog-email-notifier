use serde::Deserialize;
use anyhow::{Context, Result};

#[derive(Deserialize, Debug)]
pub struct Config {
    pub watch: WatchConfig,
    pub email: EmailConfig,
}

#[derive(Deserialize, Debug)]
pub struct WatchConfig {
    pub file: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EmailConfig {
    pub smtp_server: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
    pub to: String,
}

impl Config {
    pub fn load(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path))?;

        config.validate()?;

        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.watch.file.is_empty() {
            anyhow::bail!("Watch file path cannot be empty");
        }

        if self.email.smtp_server.is_empty() {
            anyhow::bail!("SMTP server cannot be empty");
        }

        if self.email.smtp_port == 0 {
            anyhow::bail!("SMTP port must be greater than 0");
        }

        if self.email.username.is_empty() {
            anyhow::bail!("Email username cannot be empty");
        }

        if self.email.from.is_empty() {
            anyhow::bail!("From email address cannot be empty");
        }

        if self.email.to.is_empty() {
            anyhow::bail!("To email address cannot be empty");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validation() {
        let config = Config {
            watch: WatchConfig {
                file: "/path/to/log".to_string(),
            },
            email: EmailConfig {
                smtp_server: "smtp.example.com".to_string(),
                smtp_port: 587,
                username: "user".to_string(),
                password: "pass".to_string(),
                from: "from@example.com".to_string(),
                to: "to@example.com".to_string(),
            },
        };

        assert!(config.validate().is_ok());
    }
}
