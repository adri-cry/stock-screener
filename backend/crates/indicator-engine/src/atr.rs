use crate::types::Candle;

pub fn atr(candles: &[Candle], period: usize) -> Option<f64> {
    if candles.len() < period + 1 || period == 0 {
        return None;
    }
    let mut trs = Vec::with_capacity(candles.len() - 1);
    for i in 1..candles.len() {
        let c = &candles[i];
        let prev_close = candles[i - 1].close;
        let tr = (c.high - c.low)
            .max((c.high - prev_close).abs())
            .max((c.low - prev_close).abs());
        trs.push(tr);
    }
    let mut value = trs[..period].iter().sum::<f64>() / period as f64;
    for tr in trs.iter().skip(period) {
        value = (value * (period as f64 - 1.0) + tr) / period as f64;
    }
    Some(value)
}
