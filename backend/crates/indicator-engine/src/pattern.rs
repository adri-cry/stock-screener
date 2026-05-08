use crate::types::Candle;

fn body(c: &Candle) -> f64 {
    (c.close - c.open).abs()
}
fn range(c: &Candle) -> f64 {
    (c.high - c.low).max(0.01)
}
fn bullish(c: &Candle) -> bool {
    c.close > c.open
}
fn bearish(c: &Candle) -> bool {
    c.open > c.close
}

pub fn detect_doji(candles: &[Candle]) -> bool {
    candles
        .last()
        .map(|c| body(c) / range(c) <= 0.1)
        .unwrap_or(false)
}

pub fn detect_hammer(candles: &[Candle]) -> bool {
    candles
        .last()
        .map(|c| {
            let lower = c.open.min(c.close) - c.low;
            let upper = c.high - c.open.max(c.close);
            lower >= body(c) * 2.0 && upper <= body(c)
        })
        .unwrap_or(false)
}

pub fn detect_bullish_engulfing(candles: &[Candle]) -> bool {
    if candles.len() < 2 {
        return false;
    }
    let a = &candles[candles.len() - 2];
    let b = &candles[candles.len() - 1];
    bearish(a) && bullish(b) && b.open <= a.close && b.close >= a.open
}

pub fn detect_bearish_engulfing(candles: &[Candle]) -> bool {
    if candles.len() < 2 {
        return false;
    }
    let a = &candles[candles.len() - 2];
    let b = &candles[candles.len() - 1];
    bullish(a) && bearish(b) && b.open >= a.close && b.close <= a.open
}

pub fn detect_morning_star(candles: &[Candle]) -> bool {
    if candles.len() < 3 {
        return false;
    }
    let a = &candles[candles.len() - 3];
    let b = &candles[candles.len() - 2];
    let c = &candles[candles.len() - 1];
    bearish(a) && body(b) < body(a) * 0.5 && bullish(c) && c.close > (a.open + a.close) / 2.0
}

pub fn detect_evening_star(candles: &[Candle]) -> bool {
    if candles.len() < 3 {
        return false;
    }
    let a = &candles[candles.len() - 3];
    let b = &candles[candles.len() - 2];
    let c = &candles[candles.len() - 1];
    bullish(a) && body(b) < body(a) * 0.5 && bearish(c) && c.close < (a.open + a.close) / 2.0
}
