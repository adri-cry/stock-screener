use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub database_url: String,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub telegram_bot_token: String,
    pub telegram_chat_id: String,
    pub api_port: u16,
    pub frontend_url: String,
    pub scrape_interval_minutes: u64,
    pub news_scrape_interval_minutes: u64,
    pub fundamental_sync_interval_hours: u64,
    pub max_concurrent_scrapes: usize,
    pub rate_limit_delay_ms: u64,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let get =
            |key: &str, default: &str| std::env::var(key).unwrap_or_else(|_| default.to_string());
        Self {
            database_url: get(
                "DATABASE_URL",
                "postgresql://screener:screener123@localhost:5432/screener_db",
            ),
            ollama_base_url: get("OLLAMA_BASE_URL", "http://localhost:11434"),
            ollama_model: get("OLLAMA_MODEL", "gemma4"),
            telegram_bot_token: get("TELEGRAM_BOT_TOKEN", "disabled"),
            telegram_chat_id: get("TELEGRAM_CHAT_ID", "disabled"),
            api_port: get("API_PORT", "8080").parse().unwrap_or(8080),
            frontend_url: get("FRONTEND_URL", "http://localhost:3000"),
            scrape_interval_minutes: get("SCRAPE_INTERVAL_MINUTES", "5").parse().unwrap_or(5),
            news_scrape_interval_minutes: get("NEWS_SCRAPE_INTERVAL_MINUTES", "15")
                .parse()
                .unwrap_or(15),
            fundamental_sync_interval_hours: get("FUNDAMENTAL_SYNC_INTERVAL_HOURS", "24")
                .parse()
                .unwrap_or(24),
            max_concurrent_scrapes: get("MAX_CONCURRENT_SCRAPES", "10").parse().unwrap_or(10),
            rate_limit_delay_ms: get("RATE_LIMIT_DELAY_MS", "2000").parse().unwrap_or(2000),
            jwt_secret: get(
                "JWT_SECRET",
                "stock_screener_local_secret_change_before_public_use_2026",
            ),
            jwt_expiry_hours: get("JWT_EXPIRY_HOURS", "24").parse().unwrap_or(24),
        }
    }
}
