use crate::ollama::OllamaClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalAnalysis {
    pub valuation: String,
    pub quality_score: u8,
    pub pbv_assessment: String,
    pub growth_trend: String,
    pub summary: String,
}

pub async fn analyze(
    ollama: &OllamaClient,
    ticker: &str,
    context: &str,
) -> Result<FundamentalAnalysis> {
    let system = r#"Kamu adalah analis fundamental saham IDX dengan spesialisasi valuasi perusahaan Indonesia.
Kamu memahami karakteristik tiap sektor di BEI.
Kamu hanya memberikan jawaban dalam format JSON yang valid, tanpa teks tambahan apapun.
Berikan penilaian apakah valuasi saham ini mendukung atau menghambat momentum scalping."#;
    let prompt = format!(
        r#"Analisis data fundamental berikut untuk saham {ticker}:

{context}

Jawab HANYA dengan JSON valid:
{{"valuation":"fair_value","quality_score":50,"pbv_assessment":"netral","growth_trend":"stable","summary":"ringkasan fundamental dalam bahasa Indonesia"}}"#,
        ticker = ticker,
        context = context
    );
    let response = ollama.generate(&prompt, system).await.unwrap_or_default();
    let cleaned = response.trim();
    Ok(
        serde_json::from_str(cleaned).unwrap_or_else(|_| FundamentalAnalysis {
            valuation: "fair_value".to_string(),
            quality_score: 50,
            pbv_assessment: "Data belum cukup untuk menilai PBV secara sektoral.".to_string(),
            growth_trend: "stable".to_string(),
            summary: "Ollama belum memberi JSON valid; fundamental disetel netral.".to_string(),
        }),
    )
}
