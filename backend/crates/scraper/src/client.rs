use rand::{seq::SliceRandom, Rng};
use reqwest::header::{HeaderMap, HeaderValue, USER_AGENT};
use std::time::Duration;
use thiserror::Error;
use tokio::time::sleep;

#[derive(Debug, Error)]
pub enum ScraperError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("request failed after retries: {0}")]
    Failed(String),
}

pub type Result<T> = std::result::Result<T, ScraperError>;

#[derive(Clone)]
pub struct ScraperClient {
    client: reqwest::Client,
    user_agents: Vec<&'static str>,
    rate_limit_delay_ms: u64,
}

impl ScraperClient {
    pub fn new(rate_limit_delay_ms: u64) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .cookie_store(true)
            .build()?;
        Ok(Self {
            client,
            rate_limit_delay_ms,
            user_agents: vec![
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0 Safari/537.36",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_4) AppleWebKit/605.1.15 Version/17.4 Safari/605.1.15",
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/123.0 Safari/537.36",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:125.0) Gecko/20100101 Firefox/125.0",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 14.4; rv:124.0) Gecko/20100101 Firefox/124.0",
                "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 Version/17.4 Mobile/15E148 Safari/604.1",
                "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/124.0 Safari/537.36",
            ],
        })
    }

    pub fn get_random_ua(&self) -> &str {
        self.user_agents
            .choose(&mut rand::thread_rng())
            .copied()
            .unwrap_or(self.user_agents[0])
    }

    pub async fn get(&self, url: &str) -> Result<String> {
        let mut last_error = String::new();
        for attempt in 0..3 {
            let jitter = rand::thread_rng().gen_range(1000..=3000);
            sleep(Duration::from_millis(self.rate_limit_delay_ms.max(jitter))).await;
            let mut headers = HeaderMap::new();
            headers.insert(
                USER_AGENT,
                HeaderValue::from_str(self.get_random_ua())
                    .unwrap_or(HeaderValue::from_static("Mozilla/5.0")),
            );
            match self.client.get(url).headers(headers).send().await {
                Ok(resp) if resp.status().is_success() => {
                    return resp.text().await.map_err(ScraperError::Http)
                }
                Ok(resp) => last_error = format!("status {}", resp.status()),
                Err(err) => last_error = err.to_string(),
            }
            sleep(Duration::from_millis(500 * 2_u64.pow(attempt))).await;
        }
        Err(ScraperError::Failed(last_error))
    }
}
