use anyhow::Context;

const DEFAULT_PORT: u16 = 8000;

pub struct Config {
    pub discord_token: String,
    pub discord_guild_id: u64,
    pub database_url: String,
    pub github_token: String,
    pub bot_api_key: String,
    pub coin_gecko_api_key: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let required = |key: &str| {
            lookup(key)
                .filter(|value| !value.trim().is_empty())
                .with_context(|| format!("missing environment variable: {key}"))
        };

        Ok(Self {
            discord_token: required("DISCORD_TOKEN")?,
            discord_guild_id: required("DISCORD_GUILD_ID")?
                .parse()
                .ok()
                .filter(|id| *id != 0)
                .context("DISCORD_GUILD_ID must be a positive integer")?,
            database_url: required("DATABASE_URL")?,
            github_token: required("GITHUB_TOKEN")?,
            bot_api_key: required("API_KEY")?,
            coin_gecko_api_key: required("COIN_GECKO_API_KEY")?,
            port: match lookup("PORT") {
                Some(port) => port.parse().context("PORT must be a valid port number")?,
                None => DEFAULT_PORT,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(key: &str) -> Option<String> {
        match key {
            "PORT" => None,
            "DISCORD_GUILD_ID" => Some("42".to_string()),
            _ => Some("value".to_string()),
        }
    }

    #[test]
    fn uses_default_port() {
        let config = Config::from_lookup(lookup).unwrap();

        assert_eq!(config.port, DEFAULT_PORT);
        assert_eq!(config.discord_guild_id, 42);
    }

    #[test]
    fn reports_missing_variable() {
        let result = Config::from_lookup(|key| lookup(key).filter(|_| key != "API_KEY"));

        assert_eq!(
            result.err().unwrap().to_string(),
            "missing environment variable: API_KEY"
        );
    }

    #[test]
    fn rejects_invalid_guild_id() {
        let result = Config::from_lookup(|key| match key {
            "DISCORD_GUILD_ID" => Some("0".to_string()),
            _ => lookup(key),
        });

        assert!(result.is_err());
    }
}
