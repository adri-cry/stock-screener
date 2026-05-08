use crate::rules::{default_rules, ScreenerContext};
use db::queries::{fundamentals, indicators, ohlcv, stocks};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenerResult {
    pub ticker: String,
    pub total_score: f64,
    pub triggered_rules: Vec<TriggeredRule>,
    pub should_analyze: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggeredRule {
    pub rule_name: String,
    pub score: f64,
    pub weight: f64,
    pub description: String,
}

pub async fn run_screener(pool: &PgPool) -> anyhow::Result<Vec<ScreenerResult>> {
    let threshold: f64 = std::env::var("SCREENER_THRESHOLD")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40.0);
    let rules = default_rules();
    let mut results = Vec::new();
    for stock in stocks::get_all_active_stocks(pool).await? {
        let mut rows = ohlcv::get_ohlcv_range(pool, &stock.ticker, 30).await?;
        rows.sort_by_key(|r| r.date);
        let Some(ind) = indicators::get_latest_indicators(pool, &stock.ticker).await? else {
            continue;
        };
        let fundamental = fundamentals::get_latest_fundamental(pool, &stock.ticker).await?;
        let ctx = ScreenerContext {
            ticker: stock.ticker.clone(),
            ohlcv: rows,
            indicators: ind,
            fundamentals: fundamental,
            recent_news_count: 0,
        };
        let mut total = 0.0;
        let mut triggered = Vec::new();
        for rule in &rules {
            if let Some(score) = rule.evaluate(&ctx) {
                let contribution = score * rule.weight();
                total += contribution;
                triggered.push(TriggeredRule {
                    rule_name: rule.name().to_string(),
                    score,
                    weight: rule.weight(),
                    description: rule.description(),
                });
            }
        }
        let normalized = total.min(100.0);
        if normalized >= threshold {
            let json = serde_json::to_value(&triggered)?;
            let decimal = Decimal::from_f64_retain(normalized).unwrap_or(Decimal::ZERO);
            let _ = db::queries::screener::enqueue_for_analysis(pool, &stock.ticker, decimal, json)
                .await;
        }
        results.push(ScreenerResult {
            ticker: stock.ticker,
            total_score: normalized,
            triggered_rules: triggered,
            should_analyze: normalized >= threshold,
        });
    }
    results.sort_by(|a, b| {
        b.total_score
            .partial_cmp(&a.total_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(results)
}
