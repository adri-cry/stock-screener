use crate::agents::fundamental_agent::FundamentalAnalysis;
use crate::agents::news_agent::NewsAnalysis;
use crate::agents::technical_agent::TechnicalAnalysis;
use crate::ollama::OllamaClient;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestratorResult {
    pub signal: String,
    pub confidence: u8,
    pub tp1: Option<f64>,
    pub tp2: Option<f64>,
    pub stop_loss: Option<f64>,
    pub risk_reward: Option<f64>,
    pub final_narrative: String,
}

fn deterministic_fallback(
    price: f64,
    atr: f64,
    t: &TechnicalAnalysis,
    n: &NewsAnalysis,
    f: &FundamentalAnalysis,
) -> OrchestratorResult {
    let tech = match t.signal.as_str() {
        "bullish" => 1.0,
        "bearish" => -1.0,
        _ => 0.0,
    } * t.confidence as f64
        / 100.0;
    let news = match n.sentiment.as_str() {
        "positive" => 1.0,
        "negative" => -1.0,
        _ => 0.0,
    } * n.sentiment_score.abs().max(0.3);
    let fund = match f.valuation.as_str() {
        "undervalued" => 0.7,
        "overvalued" => -0.5,
        _ => 0.0,
    } + (f.quality_score as f64 - 50.0) / 150.0;
    let score = tech * 0.4 + news * 0.3 + fund * 0.3;
    let signal = if score >= 0.65 {
        "STRONG_BUY"
    } else if score >= 0.25 {
        "BUY"
    } else if score <= -0.65 {
        "STRONG_AVOID"
    } else if score <= -0.25 {
        "AVOID"
    } else {
        "WAIT"
    };
    let risk = atr.max(price * 0.012);
    let buyish = signal == "BUY" || signal == "STRONG_BUY";
    OrchestratorResult {
        signal: signal.to_string(),
        confidence: (score.abs() * 100.0).clamp(35.0, 92.0) as u8,
        tp1: buyish.then_some(price + risk * 1.5),
        tp2: buyish.then_some(price + risk * 2.3),
        stop_loss: Some(if buyish { price - risk } else { price + risk }),
        risk_reward: buyish.then_some(1.5),
        final_narrative: format!("Keputusan berbasis gabungan teknikal, berita, dan fundamental menghasilkan sinyal {}. Stop loss wajib dipasang karena horizon scalping 1-3 hari sangat sensitif pada volatilitas intraday. Gunakan ukuran posisi konservatif dan validasi ulang saat market bergerak cepat.", signal),
    }
}

pub async fn synthesize(
    ollama: &OllamaClient,
    ticker: &str,
    ticker_price: f64,
    atr: f64,
    technical: &TechnicalAnalysis,
    news: &NewsAnalysis,
    fundamental: &FundamentalAnalysis,
) -> Result<OrchestratorResult> {
    let fallback = deterministic_fallback(ticker_price, atr, technical, news, fundamental);
    let system = "Kamu adalah kepala analis investasi yang berpengalaman di pasar modal Indonesia. Kamu mensintesis analisis teknikal, berita, dan fundamental untuk keputusan akhir scalping. Kamu hanya memberikan jawaban dalam format JSON yang valid, tanpa teks tambahan apapun. Kamu sangat disiplin dalam manajemen risiko: stop loss WAJIB ada, risk:reward minimal 1:1.5.";
    let prompt = format!(
        "Buat keputusan akhir untuk scalping saham {} (harga saat ini: Rp{}).\n\nTEKNIKAL ({}%): signal {}, {}. Support {:?}, Resistance {:?}.\nBERITA: sentimen {} score {}, {}. Katalis {:?}. Risiko {:?}.\nFUNDAMENTAL: valuasi {}, kualitas {}/100, {}.\nATR(14): {}.\nJawab HANYA JSON valid dengan signal, confidence, tp1, tp2, stop_loss, risk_reward, final_narrative.",
        ticker, ticker_price, technical.confidence, technical.signal, technical.summary, technical.support_level, technical.resistance_level,
        news.sentiment, news.sentiment_score, news.summary, news.catalysts, news.risks, fundamental.valuation, fundamental.quality_score, fundamental.summary, atr
    );
    let response = ollama.generate(&prompt, system).await.unwrap_or_default();
    let cleaned = response.trim();
    Ok(serde_json::from_str(cleaned).unwrap_or(fallback))
}
