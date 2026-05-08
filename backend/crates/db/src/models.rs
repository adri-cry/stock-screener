use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Stock {
    pub ticker: String,
    pub name: String,
    pub sector: Option<String>,
    pub subsector: Option<String>,
    pub market_cap: Option<i64>,
    pub listing_date: Option<NaiveDate>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OhlcvDaily {
    pub id: i64,
    pub ticker: Option<String>,
    pub date: NaiveDate,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: i64,
    pub value: Option<i64>,
    pub freq: Option<i32>,
    pub foreign_buy: Option<i64>,
    pub foreign_sell: Option<i64>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Indicator {
    pub id: i64,
    pub ticker: Option<String>,
    pub date: NaiveDate,
    pub rsi_14: Option<Decimal>,
    pub macd_line: Option<Decimal>,
    pub macd_signal: Option<Decimal>,
    pub macd_histogram: Option<Decimal>,
    pub bb_upper: Option<Decimal>,
    pub bb_middle: Option<Decimal>,
    pub bb_lower: Option<Decimal>,
    pub bb_bandwidth: Option<Decimal>,
    pub ma_5: Option<Decimal>,
    pub ma_20: Option<Decimal>,
    pub ma_50: Option<Decimal>,
    pub ema_12: Option<Decimal>,
    pub ema_26: Option<Decimal>,
    pub volume_avg_5: Option<i64>,
    pub volume_avg_20: Option<i64>,
    pub volume_ratio: Option<Decimal>,
    pub atr_14: Option<Decimal>,
    pub stoch_k: Option<Decimal>,
    pub stoch_d: Option<Decimal>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct NewsArticle {
    pub id: i64,
    pub ticker: Option<String>,
    pub title: String,
    pub summary: Option<String>,
    pub url: String,
    pub source: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub sentiment: Option<String>,
    pub sentiment_score: Option<Decimal>,
    pub is_processed: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Fundamental {
    pub id: i64,
    pub ticker: Option<String>,
    pub period: String,
    pub period_type: Option<String>,
    pub revenue: Option<i64>,
    pub net_income: Option<i64>,
    pub total_assets: Option<i64>,
    pub total_equity: Option<i64>,
    pub total_debt: Option<i64>,
    pub eps: Option<Decimal>,
    pub bvps: Option<Decimal>,
    pub roe: Option<Decimal>,
    pub roa: Option<Decimal>,
    pub der: Option<Decimal>,
    pub pbv: Option<Decimal>,
    pub per: Option<Decimal>,
    pub dividend_yield: Option<Decimal>,
    pub gross_margin: Option<Decimal>,
    pub net_margin: Option<Decimal>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ScreenerQueue {
    pub id: i64,
    pub ticker: Option<String>,
    pub score: Option<Decimal>,
    pub triggered_rules: Option<Value>,
    pub status: Option<String>,
    pub queued_at: Option<DateTime<Utc>>,
    pub processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AgentResult {
    pub id: i64,
    pub ticker: Option<String>,
    pub analysis_date: NaiveDate,
    pub signal: String,
    pub confidence: Option<i32>,
    pub tp1: Option<Decimal>,
    pub tp2: Option<Decimal>,
    pub stop_loss: Option<Decimal>,
    pub risk_reward: Option<Decimal>,
    pub technical_summary: Option<String>,
    pub news_summary: Option<String>,
    pub fundamental_summary: Option<String>,
    pub final_narrative: Option<String>,
    pub raw_technical_json: Option<Value>,
    pub raw_news_json: Option<Value>,
    pub raw_fundamental_json: Option<Value>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AlertSent {
    pub id: i64,
    pub ticker: Option<String>,
    pub agent_result_id: Option<i64>,
    pub message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub telegram_message_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub plan: Option<String>,
    pub plan_expires_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Watchlist {
    pub id: i64,
    pub user_id: Option<Uuid>,
    pub ticker: Option<String>,
    pub added_at: Option<DateTime<Utc>>,
}
