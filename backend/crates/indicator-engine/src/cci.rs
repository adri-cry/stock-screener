use crate::types::Candle;

pub fn cci(candles: &[Candle], period: usize) -> Option<f64> {
    if candles.len() < period {
        return None;
    }

    let n = period as f64;
    let last_idx = candles.len() - 1;
    let mut tp_sum = 0.0;

    for i in 0..period {
        let c = &candles[last_idx - i];
        let tp = (c.high + c.low + c.close) / 3.0;
        tp_sum += tp;
    }

    let sma = tp_sum / n;

    let mut mad = 0.0;
    for i in 0..period {
        let c = &candles[last_idx - i];
        let tp = (c.high + c.low + c.close) / 3.0;
        mad += (tp - sma).abs();
    }
    let mad = mad / n;

    let current_tp = (candles[last_idx].high + candles[last_idx].low + candles[last_idx].close) / 3.0;

    if mad == 0.0 {
        return None;
    }

    let cci_val = (current_tp - sma) / (0.015 * mad);

    Some(cci_val)
}