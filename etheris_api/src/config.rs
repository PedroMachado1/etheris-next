use std::fmt;

use etheris_common::config::resolve_database_name;

pub const DEFAULT_DEV_SESSION_SECRET: &str = "etheris-next-dev-session-secret";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiConfigError {
    MissingVar(&'static str),
    InvalidVar {
        name: &'static str,
        value: String,
        reason: &'static str,
    },
}

impl fmt::Display for ApiConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingVar(name) => write!(f, "missing required environment variable: {name}"),
            Self::InvalidVar {
                name,
                value,
                reason,
            } => write!(f, "invalid environment variable {name}={value:?}: {reason}"),
        }
    }
}

impl std::error::Error for ApiConfigError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    pub bind_addr: String,
    pub debug: bool,
    pub database_uri: String,
    pub database_name: String,
    pub discord_client_id: Option<String>,
    pub discord_client_secret: Option<String>,
    pub discord_redirect_uri: String,
    pub session_secret: String,
    pub using_fallback_dev_secret: bool,
    pub dev_login_enabled: bool,
    pub cookie_secure: bool,
    pub web_dist_dir: String,
    pub cors_origin: Option<String>,
    pub rust_log: String,
}

fn parse_bool_opt(
    name: &'static str,
    raw: Option<String>,
    default: bool,
) -> Result<bool, ApiConfigError> {
    let Some(value) = raw else {
        return Ok(default);
    };
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(ApiConfigError::InvalidVar {
            name,
            value,
            reason: "expected boolean (true/false)",
        }),
    }
}

impl ApiConfig {
    pub fn from_env() -> Result<Self, ApiConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn oauth_configured(&self) -> bool {
        self.discord_client_id.is_some() && self.discord_client_secret.is_some()
    }

    pub fn from_lookup<F>(lookup: F) -> Result<Self, ApiConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let get_non_empty = |key: &str| {
            lookup(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };

        let debug = parse_bool_opt("ETHERIS_DEBUG", get_non_empty("ETHERIS_DEBUG"), false)?;
        let dev_login_enabled = parse_bool_opt(
            "API_DEV_LOGIN_ENABLED",
            get_non_empty("API_DEV_LOGIN_ENABLED"),
            false,
        )?;

        let bind_addr =
            get_non_empty("API_BIND_ADDR").unwrap_or_else(|| "0.0.0.0:8080".to_string());
        let database_uri =
            get_non_empty("DATABASE_URI").ok_or(ApiConfigError::MissingVar("DATABASE_URI"))?;
        let database_name = resolve_database_name(debug, get_non_empty("DATABASE_NAME").as_deref());

        let discord_client_id = get_non_empty("DISCORD_CLIENT_ID");
        let discord_client_secret = get_non_empty("DISCORD_CLIENT_SECRET");
        let discord_redirect_uri = get_non_empty("DISCORD_REDIRECT_URI")
            .unwrap_or_else(|| "http://localhost:8080/api/auth/callback".to_string());

        let (session_secret, using_fallback_dev_secret) = match get_non_empty("API_SESSION_SECRET")
        {
            Some(secret) => {
                if secret.len() < 16 {
                    return Err(ApiConfigError::InvalidVar {
                        name: "API_SESSION_SECRET",
                        value: "<redacted>".to_string(),
                        reason: "must be at least 16 characters",
                    });
                }
                (secret, false)
            }
            None if dev_login_enabled => (DEFAULT_DEV_SESSION_SECRET.to_string(), true),
            None => return Err(ApiConfigError::MissingVar("API_SESSION_SECRET")),
        };

        let cookie_secure = parse_bool_opt(
            "API_COOKIE_SECURE",
            get_non_empty("API_COOKIE_SECURE"),
            discord_redirect_uri.starts_with("https://"),
        )?;

        let web_dist_dir = get_non_empty("WEB_DIST_DIR").unwrap_or_else(|| "web/dist".to_string());
        let cors_origin = get_non_empty("API_CORS_ORIGIN");
        let rust_log = get_non_empty("RUST_LOG").unwrap_or_else(|| {
            if debug {
                "info,etheris_api=debug".to_string()
            } else {
                "info".to_string()
            }
        });

        Ok(Self {
            bind_addr,
            debug,
            database_uri,
            database_name,
            discord_client_id,
            discord_client_secret,
            discord_redirect_uri,
            session_secret,
            using_fallback_dev_secret,
            dev_login_enabled,
            cookie_secure,
            web_dist_dir,
            cors_origin,
            rust_log,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn map_lookup(entries: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = entries
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn release_defaults_require_database_and_session_secret() {
        let missing_secret =
            ApiConfig::from_lookup(map_lookup(&[("DATABASE_URI", "mongodb://localhost:27017")]))
                .unwrap_err();
        assert_eq!(
            missing_secret,
            ApiConfigError::MissingVar("API_SESSION_SECRET")
        );

        let short_secret = ApiConfig::from_lookup(map_lookup(&[
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("API_SESSION_SECRET", "short"),
        ]))
        .unwrap_err();
        assert!(matches!(
            short_secret,
            ApiConfigError::InvalidVar {
                name: "API_SESSION_SECRET",
                ..
            }
        ));
    }

    #[test]
    fn valid_release_and_dev_login_configs_parse_cleanly() {
        let release = ApiConfig::from_lookup(map_lookup(&[
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("API_SESSION_SECRET", "super-secret-session-key-1234"),
            ("DISCORD_CLIENT_ID", "cid"),
            ("DISCORD_CLIENT_SECRET", "csec"),
            (
                "DISCORD_REDIRECT_URI",
                "https://etheris.example.com/api/auth/callback",
            ),
        ]))
        .unwrap();

        assert_eq!(release.bind_addr, "0.0.0.0:8080");
        assert_eq!(release.database_name, "etheris_next_release");
        assert!(!release.dev_login_enabled);
        assert!(release.oauth_configured());
        assert!(release.cookie_secure);
        assert!(!release.using_fallback_dev_secret);

        let dev = ApiConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "true"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DATABASE_NAME", "custom_web_db"),
            ("API_DEV_LOGIN_ENABLED", "true"),
        ]))
        .unwrap();

        assert!(dev.debug);
        assert!(dev.dev_login_enabled);
        assert!(dev.using_fallback_dev_secret);
        assert!(!dev.oauth_configured());
        assert!(!dev.cookie_secure);
        assert_eq!(dev.database_name, "custom_web_db");
    }
}
