use std::time::Duration;

/// Default in-memory and HTTP cache TTL in seconds (5 minutes).
pub const DEFAULT_CACHE_TTL_SECS: u64 = 300;

/// Firestore backend connection configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirestoreConfig {
    Emulator {
        base_url: String,
        project_id: String,
    },
    Gcp {
        project_id: Option<String>,
    },
}

/// Consolidated runtime configuration for `frank-api`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub allowed_origins: Vec<String>,
    pub cache_ttl: Duration,
    pub firestore: FirestoreConfig,
    pub log_level: String,
    pub port: u16,
}

impl AppConfig {
    /// Reads runtime configuration from process environment variables.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Reads runtime configuration from an injectable lookup closure.
    #[must_use]
    pub fn from_lookup(get_var: impl Fn(&str) -> Option<String>) -> Self {
        let log_level = get_var("LOG_LEVEL")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "error".to_owned());

        let port = get_var("PORT")
            .and_then(|value| value.parse().ok())
            .unwrap_or(8000);

        let allowed_origins =
            get_var("ALLOWED_ORIGINS").map_or_default(|raw| parse_allowed_origins(&raw));

        let cache_ttl_secs = get_var("CACHE_TTL_SECONDS")
            .and_then(|value| value.parse().ok())
            .unwrap_or(DEFAULT_CACHE_TTL_SECS);
        let cache_ttl = Duration::from_secs(cache_ttl_secs);

        let env_project = get_var("GOOGLE_CLOUD_PROJECT")
            .filter(|value| !value.is_empty())
            .or_else(|| get_var("GCP_PROJECT").filter(|value| !value.is_empty()));

        let firestore = get_var("FIRESTORE_EMULATOR_HOST")
            .filter(|host| !host.is_empty())
            .map_or_else(
                || FirestoreConfig::Gcp {
                    project_id: env_project.clone(),
                },
                |host| {
                    let trimmed = host.trim_end_matches('/');
                    let base_url =
                        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                            format!("{trimmed}/v1")
                        } else {
                            format!("http://{trimmed}/v1")
                        };
                    FirestoreConfig::Emulator {
                        base_url,
                        project_id: env_project
                            .clone()
                            .unwrap_or_else(|| "demo-project".to_owned()),
                    }
                },
            );

        Self {
            allowed_origins,
            cache_ttl,
            firestore,
            log_level,
            port,
        }
    }
}

fn parse_allowed_origins(raw: &str) -> Vec<String> {
    raw.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}
