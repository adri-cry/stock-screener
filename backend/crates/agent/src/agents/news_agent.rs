use crate::ollama::OllamaClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsAnalysis {
    pub sentiment: String,
    pub sentiment_score: f64,
    pub catalysts: Vec<String>,
    pub risks: Vec<String>,
    pub summary: String,
}

pub async fn analyze(ollama: &OllamaClient, ticker: &str, context: &str) -> Result<NewsAnalysis> {
    let system = r#"Kamu adalah analis sentimen berita pasar modal Indonesia.
Kamu memahami konteks bisnis, regulasi, dan dinamika pasar IDX dengan sangat baik.
Kamu hanya memberikan jawaban dalam format JSON yang valid, tanpa teks tambahan apapun.
Fokus pada dampak berita terhadap pergerakan harga saham jangka pendek (1-3 hari)."#;
    let prompt = format!(
        r#"Analisis berita dan informasi berikut tentang saham {ticker}:

{context}

Jawab HANYA dengan JSON valid:
{{"sentiment":"neutral","sentiment_score":0.0,"catalysts":[],"risks":[],"summary":"ringkasan sentimen berita dalam bahasa Indonesia"}}"#,
        ticker = ticker,
        context = context
    );
    let response = ollama.generate(&prompt, system).await.unwrap_or_default();
    let cleaned = response.trim();
    Ok(
        serde_json::from_str(cleaned).unwrap_or_else(|_| NewsAnalysis {
            sentiment: "neutral".to_string(),
            sentiment_score: 0.0,
            catalysts: Vec::new(),
            risks: Vec::new(),
            summary: "Ollama belum memberi JSON valid; sentimen berita disetel netral.".to_string(),
        }),
    )
}
