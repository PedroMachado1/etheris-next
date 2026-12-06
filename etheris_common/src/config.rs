use std::{fmt, sync::OnceLock, time::Duration};

pub const DEFAULT_BOT_ID: &str = "1195306808860999680";
pub const DEFAULT_ADMIN_IDS: &[u64] = &[283733395165413376];
pub const DEFAULT_DATABASE_DEBUG: &str = "etheris_next_debug";
pub const DEFAULT_DATABASE_RELEASE: &str = "etheris_next_release";

pub const YEAR_LENGTH: Duration = Duration::from_secs(60 * 60 * 24 * 3); // 3 days

static BOT_ID_CACHE: OnceLock<String> = OnceLock::new();
static ADMIN_IDS_CACHE: OnceLock<Vec<u64>> = OnceLock::new();

pub fn bot_id() -> &'static str {
    BOT_ID_CACHE
        .get_or_init(|| {
            std::env::var("BOT_ID")
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_BOT_ID.to_string())
        })
        .as_str()
}

pub fn parse_admin_ids(raw: Option<&str>) -> Result<Vec<u64>, ConfigError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(DEFAULT_ADMIN_IDS.to_vec());
    };

    let mut ids = Vec::new();
    for segment in raw.split(',') {
        let trimmed = segment.trim();
        if trimmed.is_empty() {
            continue;
        }

        let parsed = trimmed
            .parse::<u64>()
            .map_err(|_| ConfigError::InvalidVar {
                name: "ADMIN_IDS",
                value: raw.to_string(),
                reason: "expected comma-separated non-zero Discord user IDs",
            })?;

        if parsed == 0 {
            return Err(ConfigError::InvalidVar {
                name: "ADMIN_IDS",
                value: raw.to_string(),
                reason: "expected comma-separated non-zero Discord user IDs",
            });
        }

        if !ids.contains(&parsed) {
            ids.push(parsed);
        }
    }

    if ids.is_empty() {
        return Ok(DEFAULT_ADMIN_IDS.to_vec());
    }

    Ok(ids)
}

pub fn admin_ids() -> &'static [u64] {
    ADMIN_IDS_CACHE
        .get_or_init(|| {
            let raw = std::env::var("ADMIN_IDS").ok();
            parse_admin_ids(raw.as_deref()).unwrap_or_else(|_| DEFAULT_ADMIN_IDS.to_vec())
        })
        .as_slice()
}

pub fn is_admin(user_id: u64) -> bool {
    admin_ids().contains(&user_id)
}

pub fn resolve_database_name(debug: bool, override_name: Option<&str>) -> String {
    if let Some(name) = override_name.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_string();
    }

    if debug {
        DEFAULT_DATABASE_DEBUG.to_string()
    } else {
        DEFAULT_DATABASE_RELEASE.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    MissingVar(&'static str),
    InvalidVar {
        name: &'static str,
        value: String,
        reason: &'static str,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingVar(name) => {
                write!(f, "missing required environment variable: {name}")
            }
            ConfigError::InvalidVar {
                name,
                value,
                reason,
            } => {
                write!(f, "invalid environment variable {name}={value:?}: {reason}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub debug: bool,
    pub discord_token: String,
    pub database_uri: String,
    pub database_name: String,
    pub bot_id: String,
    pub admin_ids: Vec<u64>,
    pub debug_guild_id: Option<u64>,
    pub rust_log: String,
}

impl RuntimeConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let get_non_empty = |key: &str| {
            lookup(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };

        let debug = match get_non_empty("ETHERIS_DEBUG") {
            None => false,
            Some(value) => match value.to_ascii_lowercase().as_str() {
                "1" | "true" | "yes" | "on" => true,
                "0" | "false" | "no" | "off" => false,
                _ => {
                    return Err(ConfigError::InvalidVar {
                        name: "ETHERIS_DEBUG",
                        value,
                        reason: "expected boolean (true/false)",
                    });
                }
            },
        };

        let discord_token = if debug {
            get_non_empty("DEBUG_DISCORD_TOKEN")
                .or_else(|| get_non_empty("DISCORD_TOKEN"))
                .ok_or(ConfigError::MissingVar(
                    "DEBUG_DISCORD_TOKEN (or DISCORD_TOKEN)",
                ))?
        } else {
            get_non_empty("DISCORD_TOKEN").ok_or(ConfigError::MissingVar("DISCORD_TOKEN"))?
        };

        let database_uri =
            get_non_empty("DATABASE_URI").ok_or(ConfigError::MissingVar("DATABASE_URI"))?;

        let database_name = resolve_database_name(debug, get_non_empty("DATABASE_NAME").as_deref());

        let bot_id = get_non_empty("BOT_ID").unwrap_or_else(|| DEFAULT_BOT_ID.to_string());
        let admin_ids = parse_admin_ids(get_non_empty("ADMIN_IDS").as_deref())?;

        let debug_guild_id = match get_non_empty("DEBUG_GUILD_ID") {
            None => None,
            Some(value) => {
                let parsed = value.parse::<u64>().map_err(|_| ConfigError::InvalidVar {
                    name: "DEBUG_GUILD_ID",
                    value: value.clone(),
                    reason: "expected non-zero Discord guild ID",
                })?;

                if parsed == 0 {
                    return Err(ConfigError::InvalidVar {
                        name: "DEBUG_GUILD_ID",
                        value,
                        reason: "expected non-zero Discord guild ID",
                    });
                }

                Some(parsed)
            }
        };

        let rust_log = get_non_empty("RUST_LOG").unwrap_or_else(|| {
            if debug {
                "info,etheris=debug,main=debug".to_string()
            } else {
                "info".to_string()
            }
        });

        Ok(Self {
            debug,
            discord_token,
            database_uri,
            database_name,
            bot_id,
            admin_ids,
            debug_guild_id,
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
    fn release_defaults_use_etheris_next_release_and_default_bot_id() {
        let cfg = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
        ]))
        .expect("release config should succeed");

        assert!(!cfg.debug);
        assert_eq!(cfg.discord_token, "prod-token");
        assert_eq!(cfg.database_uri, "mongodb://localhost:27017");
        assert_eq!(cfg.database_name, DEFAULT_DATABASE_RELEASE);
        assert_eq!(cfg.database_name, "etheris_next_release");
        assert_eq!(cfg.bot_id, DEFAULT_BOT_ID);
        assert_eq!(cfg.admin_ids, vec![283733395165413376]);
        assert!(!cfg.admin_ids.contains(&518830049949122571));
        assert_eq!(cfg.debug_guild_id, None);
        assert_eq!(cfg.rust_log, "info");
    }

    #[test]
    fn debug_mode_prefers_debug_token_and_falls_back_to_discord_token() {
        let cfg_with_debug_token = RuntimeConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "true"),
            ("DISCORD_TOKEN", "prod-token"),
            ("DEBUG_DISCORD_TOKEN", "debug-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DEBUG_GUILD_ID", "562364424002994189"),
            ("BOT_ID", "999888777"),
        ]))
        .expect("debug config with debug token should succeed");

        assert!(cfg_with_debug_token.debug);
        assert_eq!(cfg_with_debug_token.discord_token, "debug-token");
        assert_eq!(cfg_with_debug_token.database_name, "etheris_next_debug");
        assert_eq!(
            cfg_with_debug_token.debug_guild_id,
            Some(562364424002994189)
        );
        assert_eq!(cfg_with_debug_token.bot_id, "999888777");
        assert_eq!(
            cfg_with_debug_token.rust_log,
            "info,etheris=debug,main=debug"
        );

        let cfg_fallback = RuntimeConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "1"),
            ("DISCORD_TOKEN", "prod-token"),
            ("DEBUG_DISCORD_TOKEN", "   "),
            ("DATABASE_URI", "mongodb://localhost:27017"),
        ]))
        .expect("debug config should fall back to DISCORD_TOKEN");

        assert!(cfg_fallback.debug);
        assert_eq!(cfg_fallback.discord_token, "prod-token");
        assert_eq!(cfg_fallback.debug_guild_id, None);
    }

    #[test]
    fn database_name_override_applies_to_debug_and_release() {
        let release_cfg = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DATABASE_NAME", "custom_release_db"),
        ]))
        .expect("release override should succeed");
        assert_eq!(release_cfg.database_name, "custom_release_db");

        let debug_cfg = RuntimeConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "yes"),
            ("DEBUG_DISCORD_TOKEN", "dbg-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DATABASE_NAME", "  custom_debug_db  "),
        ]))
        .expect("debug override should succeed");
        assert_eq!(debug_cfg.database_name, "custom_debug_db");
    }

    #[test]
    fn invalid_debug_flag_returns_invalid_var_error() {
        let err = RuntimeConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "maybe"),
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
        ]))
        .unwrap_err();

        assert_eq!(
            err,
            ConfigError::InvalidVar {
                name: "ETHERIS_DEBUG",
                value: "maybe".to_string(),
                reason: "expected boolean (true/false)",
            }
        );
    }

    #[test]
    fn invalid_debug_guild_id_returns_error_for_non_numeric_and_zero() {
        let non_numeric = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DEBUG_GUILD_ID", "abc"),
        ]))
        .unwrap_err();
        assert_eq!(
            non_numeric,
            ConfigError::InvalidVar {
                name: "DEBUG_GUILD_ID",
                value: "abc".to_string(),
                reason: "expected non-zero Discord guild ID",
            }
        );

        let zero_id = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("DEBUG_GUILD_ID", "0"),
        ]))
        .unwrap_err();
        assert_eq!(
            zero_id,
            ConfigError::InvalidVar {
                name: "DEBUG_GUILD_ID",
                value: "0".to_string(),
                reason: "expected non-zero Discord guild ID",
            }
        );
    }

    #[test]
    fn missing_or_blank_required_vars_return_missing_var_error() {
        let missing_token = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "   "),
            ("DATABASE_URI", "mongodb://localhost:27017"),
        ]))
        .unwrap_err();
        assert_eq!(missing_token, ConfigError::MissingVar("DISCORD_TOKEN"));

        let missing_debug_token = RuntimeConfig::from_lookup(map_lookup(&[
            ("ETHERIS_DEBUG", "true"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
        ]))
        .unwrap_err();
        assert_eq!(
            missing_debug_token,
            ConfigError::MissingVar("DEBUG_DISCORD_TOKEN (or DISCORD_TOKEN)")
        );

        let missing_db = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", ""),
        ]))
        .unwrap_err();
        assert_eq!(missing_db, ConfigError::MissingVar("DATABASE_URI"));
    }

    #[test]
    fn admin_ids_uses_default_when_unset_or_empty_and_parses_overrides() {
        assert_eq!(parse_admin_ids(None).unwrap(), vec![283733395165413376]);
        assert_eq!(
            parse_admin_ids(Some("   ")).unwrap(),
            vec![283733395165413376]
        );
        assert_eq!(
            parse_admin_ids(Some(" , , ")).unwrap(),
            vec![283733395165413376]
        );
        assert!(!parse_admin_ids(None).unwrap().contains(&518830049949122571));

        let parsed = parse_admin_ids(Some(
            " 283733395165413376 , 123456789 , 283733395165413376, ",
        ))
        .expect("valid comma-separated admin IDs should parse");
        assert_eq!(parsed, vec![283733395165413376, 123456789]);

        let cfg = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("ADMIN_IDS", "111, 222, 111"),
        ]))
        .expect("runtime config with ADMIN_IDS should succeed");
        assert_eq!(cfg.admin_ids, vec![111, 222]);
    }

    #[test]
    fn invalid_admin_ids_return_invalid_var_error() {
        for raw in ["abc", "0", "283733395165413376,0", "283733395165413376,xyz"] {
            let err = parse_admin_ids(Some(raw)).unwrap_err();
            assert_eq!(
                err,
                ConfigError::InvalidVar {
                    name: "ADMIN_IDS",
                    value: raw.to_string(),
                    reason: "expected comma-separated non-zero Discord user IDs",
                }
            );
        }

        let cfg_err = RuntimeConfig::from_lookup(map_lookup(&[
            ("DISCORD_TOKEN", "prod-token"),
            ("DATABASE_URI", "mongodb://localhost:27017"),
            ("ADMIN_IDS", "not-an-id"),
        ]))
        .unwrap_err();
        assert!(matches!(
            cfg_err,
            ConfigError::InvalidVar {
                name: "ADMIN_IDS",
                ..
            }
        ));
    }
}
