use crate::moving_average::{ema, ema_series};

#[derive(Debug, Clone, Copy, Default)]
pub struct MacdResult {
    pub line: Option<f64>,
    pub signal: Option<f64>,
    pub histogram: Option<f64>,
    pub ema_12: Option<f64>,
    pub ema_26: Option<f64>,
}

pub fn macd(prices: &[f64]) -> MacdResult {
    if prices.len() < 35 {
        return MacdResult {
            ema_12: ema(prices, 12),
            ema_26: ema(prices, 26),
            ..MacdResult::default()
        };
    }
    let ema12_series = ema_series(prices, 12);
    let ema26_series = ema_series(prices, 26);
    let mut macd_values = Vec::new();
    for i in 0..prices.len() {
        if let (Some(a), Some(b)) = (ema12_series[i], ema26_series[i]) {
            macd_values.push(a - b);
        }
    }
    let signal = ema(&macd_values, 9);
    let line = macd_values.last().copied();
    let hist = match (line, signal) {
        (Some(l), Some(s)) => Some(l - s),
        _ => None,
    };
    MacdResult {
        line,
        signal,
        histogram: hist,
        ema_12: ema(prices, 12),
        ema_26: ema(prices, 26),
    }
}
