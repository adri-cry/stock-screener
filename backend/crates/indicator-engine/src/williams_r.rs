use crate::types::Candle;

pub fn williams_r(candles: &[Candle], period: usize) -> Option<f64> {
    if candles.len() < period {
        return None;
    }

    let last_idx = candles.len() - 1;
    let mut max_h = f64::NEG_INFINITY;
    let mut min_l = f64::INFINITY;

    for i in 0..period {
        let c = &candles[last_idx - i];
        max_h = max_h.max(c.high);
        min_l = min_l.min(c.low);
    }

    let close = candles[last_idx].close;
    let range = max_h - min_l;

    if range == 0.0 {
        return None;
    }

    let wr = ((max_h - close) / range) * -100.0;

    Some(wr)
}