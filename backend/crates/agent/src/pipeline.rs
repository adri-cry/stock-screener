use crate::agents::{fundamental_agent, news_agent, orchestrator, technical_agent};
use crate::context_builder::{
    build_fundamental_context, build_news_context, build_technical_context,
};
use crate::ollama::OllamaClient;
use chrono::Utc;
use db::models::AgentResult;
use db::queries::{agent_results, fundamentals, indicators, news, ohlcv, screener};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgPool;
use tokio::time::{sleep, Duration};

#[derive(Clone)]
pub struct AgentPipeline {
    ollama: OllamaClient,
    pool: PgPool,
}

fn dec(v: f64) -> Option<Decimal> {
    Decimal::from_f64_retain(v)
}

impl AgentPipeline {
    pub fn new(ollama: OllamaClient, pool: PgPool) -> Self {
        Self { ollama, pool }
    }

    pub async fn analyze_ticker(&self, ticker: &str) -> anyhow::Result<AgentResult> {
        let mut candles = ohlcv::get_ohlcv_range(&self.pool, ticker, 80).await?;
        candles.sort_by_key(|r| r.date);
        let indicator = indicators::get_latest_indicators(&self.pool, ticker)
            .await?
            .ok_or_else(|| anyhow::anyhow!("indikator belum tersedia"))?;
        let articles = news::get_articles_for_ticker(&self.pool, ticker, 10)
            .await
            .unwrap_or_default();
        let fundamental = fundamentals::get_latest_fundamental(&self.pool, ticker)
            .await
            .unwrap_or(None);
        let tech_ctx = build_technical_context(&candles, &indicator);
        let news_ctx = build_news_context(&articles, ticker);
        let fund_ctx = build_fundamental_context(&fundamental, ticker);
        let (technical, news_result, fundamental_result) = tokio::join!(
            technical_agent::analyze(&self.ollama, ticker, &tech_ctx),
            news_agent::analyze(&self.ollama, ticker, &news_ctx),
            fundamental_agent::analyze(&self.ollama, ticker, &fund_ctx)
        );
        let technical = technical?;
        let news_result = news_result?;
        let fundamental_result = fundamental_result?;
        let latest_price = candles
            .last()
            .map(|c| c.close.to_string().parse::<f64>().unwrap_or(0.0))
            .unwrap_or(0.0);
        let atr = indicator
            .atr_14
            .map(|v| v.to_string().parse::<f64>().unwrap_or(0.0))
            .unwrap_or(latest_price * 0.015);
        let final_result = orchestrator::synthesize(
            &self.ollama,
            ticker,
            latest_price,
            atr,
            &technical,
            &news_result,
            &fundamental_result,
        )
        .await?;
        let row = AgentResult {
            id: 0,
            ticker: Some(ticker.to_uppercase()),
            analysis_date: Utc::now().date_naive(),
            signal: final_result.signal,
            confidence: Some(final_result.confidence as i32),
            tp1: final_result.tp1.and_then(dec),
            tp2: final_result.tp2.and_then(dec),
            stop_loss: final_result.stop_loss.and_then(dec),
            risk_reward: final_result.risk_reward.and_then(dec),
            technical_summary: Some(technical.summary.clone()),
            news_summary: Some(news_result.summary.clone()),
            fundamental_summary: Some(fundamental_result.summary.clone()),
            final_narrative: Some(final_result.final_narrative),
            raw_technical_json: Some(json!(technical)),
            raw_news_json: Some(json!(news_result)),
            raw_fundamental_json: Some(json!(fundamental_result)),
            created_at: None,
        };
        Ok(agent_results::save_agent_result(&self.pool, &row).await?)
    }

    pub async fn run_queue_processor(&self) -> anyhow::Result<()> {
        loop {
            let queue = screener::get_pending_queue(&self.pool, 5).await?;
            for item in queue {
                let id = item.id;
                let ticker = item.ticker.clone().unwrap_or_default();
                screener::mark_queue_processing(&self.pool, id).await?;
                match self.analyze_ticker(&ticker).await {
                    Ok(_) => screener::mark_queue_done(&self.pool, id).await?,
                    Err(_) => screener::mark_queue_failed(&self.pool, id).await?,
                }
                sleep(Duration::from_secs(12)).await;
            }
            sleep(Duration::from_secs(10)).await;
        }
    }
}
