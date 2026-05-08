use crate::ollama::OllamaClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalAnalysis {
    pub signal: String,
    pub confidence: u8,
    pub support_level: Option<f64>,
    pub resistance_level: Option<f64>,
    pub key_patterns: Vec<String>,
    pub summary: String,
}

pub async fn analyze(
    ollama: &OllamaClient,
    ticker: &str,
    context: &str,
) -> Result<TechnicalAnalysis> {
    let system = r#"Kamu adalah analis teknikal saham Indonesia yang berpengalaman 10 tahun.
Kamu ahli dalam analisis candlestick, support/resistance, dan indikator teknikal.
Kamu hanya memberikan jawaban dalam format JSON yang valid, tanpa teks tambahan apapun.
Fokus pada analisis untuk scalping harian (time horizon 1-3 hari)."#;
    let prompt = format!(
        r#"Analisis data teknikal berikut untuk saham {ticker} dan berikan penilaian untuk scalping harian.

{context}

Jawab HANYA dengan JSON valid berikut:
{{"signal":"bullish","confidence":50,"support_level":null,"resistance_level":null,"key_patterns":[],"summary":"ringkasan analisis teknikal dalam bahasa Indonesia"}}"#,
        ticker = ticker,
        context = context
    );
    let response = ollama.generate(&prompt, system).await.unwrap_or_default();
    let cleaned = response.trim();
    Ok(serde_json::from_str(cleaned).unwrap_or_else(|_| TechnicalAnalysis { signal: "neutral".to_string(), confidence: 35, support_level: None, resistance_level: None, key_patterns: Vec::new(), summary: "Ollama belum memberi JSON valid; analisis teknikal disetel netral sampai inferensi lokal berhasil.".to_string() }))
}
