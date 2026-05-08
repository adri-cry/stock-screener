use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;
use tokio::time::sleep;

#[derive(Debug, Error)]
pub enum OllamaError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("ollama returned empty response")]
    Empty,
}

pub type Result<T> = std::result::Result<T, OllamaError>;

#[derive(Clone)]
pub struct OllamaClient {
    client: Client,
    base_url: String,
    model: String,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
    done: bool,
}

#[derive(Debug, Serialize)]
struct GenerateRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    system: &'a str,
    stream: bool,
}

impl OllamaClient {
    pub fn new(base_url: &str, model: &str) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(120))
                .build()
                .unwrap_or_else(|_| Client::new()),
            base_url: base_url.trim_end_matches('/').to_string(),
            model: model.to_string(),
        }
    }

    pub async fn generate(&self, prompt: &str, system: &str) -> Result<String> {
        let url = format!("{}/api/generate", self.base_url);
        let req = GenerateRequest {
            model: &self.model,
            prompt,
            system,
            stream: false,
        };
        let mut last = None;
        for attempt in 0..2 {
            match self.client.post(&url).json(&req).send().await {
                Ok(resp) => {
                    let parsed = resp.error_for_status()?.json::<OllamaResponse>().await?;
                    if parsed.done && !parsed.response.trim().is_empty() {
                        return Ok(parsed.response);
                    }
                    last = Some(OllamaError::Empty);
                }
                Err(err) => last = Some(OllamaError::Http(err)),
            }
            sleep(Duration::from_millis(800 * (attempt + 1))).await;
        }
        Err(last.unwrap_or(OllamaError::Empty))
    }

    pub async fn is_healthy(&self) -> bool {
        self.client
            .get(format!("{}/api/tags", self.base_url))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
}
