use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OhlcvRaw {
    pub date: NaiveDate,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: i64,
    pub adjusted_close: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockInfo {
    pub ticker: String,
    pub name: String,
    pub sector: Option<String>,
    pub subsector: Option<String>,
    pub market_cap: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Announcement {
    pub ticker: String,
    pub title: String,
    pub url: String,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialData {
    pub ticker: String,
    pub period: String,
    pub revenue: Option<i64>,
    pub net_income: Option<i64>,
    pub total_assets: Option<i64>,
    pub total_equity: Option<i64>,
    pub total_debt: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsRaw {
    pub ticker: Option<String>,
    pub title: String,
    pub summary: Option<String>,
    pub url: String,
    pub source: String,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalRaw {
    pub ticker: String,
    pub revenue: Option<i64>,
    pub net_income: Option<i64>,
    pub total_assets: Option<i64>,
    pub total_equity: Option<i64>,
    pub total_debt: Option<i64>,
    pub eps: Option<f64>,
    pub bvps: Option<f64>,
    pub roe: Option<f64>,
    pub roa: Option<f64>,
    pub net_margin: Option<f64>,
}
