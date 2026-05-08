use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub date: NaiveDate,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndicatorSet {
    pub rsi_14: Option<f64>,
    pub macd_line: Option<f64>,
    pub macd_signal: Option<f64>,
    pub macd_histogram: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_middle: Option<f64>,
    pub bb_lower: Option<f64>,
    pub bb_bandwidth: Option<f64>,
    pub ma_5: Option<f64>,
    pub ma_20: Option<f64>,
    pub ma_50: Option<f64>,
    pub ema_12: Option<f64>,
    pub ema_26: Option<f64>,
    pub volume_avg_5: Option<i64>,
    pub volume_avg_20: Option<i64>,
    pub volume_ratio: Option<f64>,
    pub atr_14: Option<f64>,
    pub stoch_k: Option<f64>,
    pub stoch_d: Option<f64>,
    pub ichimoku_tenkan: Option<f64>,
    pub ichimoku_kijun: Option<f64>,
    pub ichimoku_senkou_a: Option<f64>,
    pub ichimoku_senkou_b: Option<f64>,
    pub ichimoku_chikou: Option<f64>,
    pub adx: Option<f64>,
    pub cci: Option<f64>,
    pub williams_r: Option<f64>,
}
