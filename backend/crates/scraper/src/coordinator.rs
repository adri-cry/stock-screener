use crate::{sources, ScraperClient};
use db::models::{Fundamental, Indicator, NewsArticle, OhlcvDaily};
use db::queries::{fundamentals, indicators, news, ohlcv, stocks};
use indicator_engine::{calculate_all, Candle};
use rust_decimal::Decimal;
use sqlx::PgPool;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::Semaphore;
use tracing::{info, warn};

#[derive(Debug, Error)]
pub enum CoordinatorError {
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("scraper error: {0}")]
    Scraper(#[from] crate::client::ScraperError),
}

pub type Result<T> = std::result::Result<T, CoordinatorError>;

#[derive(Clone)]
pub struct ScrapingCoordinator {
    pub client: ScraperClient,
    pub pool: PgPool,
    pub semaphore: Arc<Semaphore>,
}

fn dec(v: f64) -> Decimal {
    Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO)
}

impl ScrapingCoordinator {
    pub fn new(client: ScraperClient, pool: PgPool, max_concurrent: usize) -> Self {
        Self {
            client,
            pool,
            semaphore: Arc::new(Semaphore::new(max_concurrent.max(1))),
        }
    }

    pub async fn run_ohlcv_cycle(&self) -> Result<()> {
        let list = stocks::get_all_active_stocks(&self.pool).await?;
        for stock in list {
            let Ok(permit) = self.semaphore.clone().acquire_owned().await else {
                warn!(ticker = %stock.ticker, "semaphore closed");
                continue;
            };
            let rows = match sources::yahoo_finance::fetch_ohlcv(&self.client, &stock.ticker).await
            {
                Ok(rows) => rows,
                Err(err) => {
                    warn!(ticker = %stock.ticker, error = %err, "ohlcv fetch failed");
                    drop(permit);
                    continue;
                }
            };
            let mut db_rows = Vec::new();
            for r in rows {
                db_rows.push(OhlcvDaily {
                    id: 0,
                    ticker: Some(stock.ticker.clone()),
                    date: r.date,
                    open: dec(r.open),
                    high: dec(r.high),
                    low: dec(r.low),
                    close: dec(r.close),
                    volume: r.volume,
                    value: None,
                    freq: None,
                    foreign_buy: None,
                    foreign_sell: None,
                    created_at: None,
                });
            }
            ohlcv::batch_insert_ohlcv(&self.pool, db_rows).await?;
            let recent = ohlcv::get_ohlcv_range(&self.pool, &stock.ticker, 80).await?;
            let mut candles: Vec<Candle> = recent
                .into_iter()
                .rev()
                .map(|r| Candle {
                    date: r.date,
                    open: r.open.to_string().parse().unwrap_or(0.0),
                    high: r.high.to_string().parse().unwrap_or(0.0),
                    low: r.low.to_string().parse().unwrap_or(0.0),
                    close: r.close.to_string().parse().unwrap_or(0.0),
                    volume: r.volume,
                })
                .collect();
            candles.sort_by_key(|c| c.date);
            if let Some(last) = candles.last() {
                let set = calculate_all(&candles);
                let row = Indicator {
                    id: 0,
                    ticker: Some(stock.ticker.clone()),
                    date: last.date,
                    rsi_14: set.rsi_14.map(dec),
                    macd_line: set.macd_line.map(dec),
                    macd_signal: set.macd_signal.map(dec),
                    macd_histogram: set.macd_histogram.map(dec),
                    bb_upper: set.bb_upper.map(dec),
                    bb_middle: set.bb_middle.map(dec),
                    bb_lower: set.bb_lower.map(dec),
                    bb_bandwidth: set.bb_bandwidth.map(dec),
                    ma_5: set.ma_5.map(dec),
                    ma_20: set.ma_20.map(dec),
                    ma_50: set.ma_50.map(dec),
                    ema_12: set.ema_12.map(dec),
                    ema_26: set.ema_26.map(dec),
                    volume_avg_5: set.volume_avg_5,
                    volume_avg_20: set.volume_avg_20,
                    volume_ratio: set.volume_ratio.map(dec),
                    atr_14: set.atr_14.map(dec),
                    stoch_k: set.stoch_k.map(dec),
                    stoch_d: set.stoch_d.map(dec),
                    created_at: None,
                };
                indicators::upsert_indicators(&self.pool, &row).await?;
            }
            drop(permit);
        }
        info!("ohlcv cycle finished");
        Ok(())
    }

    pub async fn run_news_cycle(&self) -> Result<()> {
        let market = sources::cnbc_id::fetch_market_news(&self.client, 20)
            .await
            .unwrap_or_default();
        let kontan = sources::kontan::fetch_news(&self.client, None, 20)
            .await
            .unwrap_or_default();
        for item in market.into_iter().chain(kontan) {
            let article = NewsArticle {
                id: 0,
                ticker: item.ticker,
                title: item.title,
                summary: item.summary,
                url: item.url,
                source: Some(item.source),
                published_at: item.published_at,
                sentiment: None,
                sentiment_score: None,
                is_processed: Some(false),
                created_at: None,
            };
            let _ = news::insert_article(&self.pool, &article).await;
        }
        Ok(())
    }

    pub async fn run_fundamental_cycle(&self) -> Result<()> {
        let list = stocks::get_all_active_stocks(&self.pool).await?;
        for stock in list {
            if let Ok(raw) =
                sources::macroaxis::fetch_fundamentals(&self.client, &stock.ticker).await
            {
                let row = Fundamental {
                    id: 0,
                    ticker: Some(raw.ticker),
                    period: chrono::Utc::now().format("%YQ%q").to_string(),
                    period_type: Some("quarterly".to_string()),
                    revenue: raw.revenue,
                    net_income: raw.net_income,
                    total_assets: raw.total_assets,
                    total_equity: raw.total_equity,
                    total_debt: raw.total_debt,
                    eps: raw.eps.map(dec),
                    bvps: raw.bvps.map(dec),
                    roe: raw.roe.map(dec),
                    roa: raw.roa.map(dec),
                    der: None,
                    pbv: None,
                    per: None,
                    dividend_yield: None,
                    gross_margin: None,
                    net_margin: raw.net_margin.map(dec),
                    created_at: None,
                };
                let _ = fundamentals::upsert_fundamental(&self.pool, &row).await;
            }
        }
        Ok(())
    }
}
