use crate::types::Candle;

pub fn volume_stats(candles: &[Candle]) -> (Option<i64>, Option<i64>, Option<f64>) {
    let avg = |period: usize| -> Option<i64> {
        if candles.len() < period {
            return None;
        }
        let sum: i64 = candles[candles.len() - period..]
            .iter()
            .map(|c| c.volume)
            .sum();
        Some(sum / period as i64)
    };
    let avg5 = avg(5);
    let avg20 = avg(20);
    let ratio = match (candles.last(), avg5) {
        (Some(last), Some(a)) if a > 0 => Some(last.volume as f64 / a as f64),
        _ => None,
    };
    (avg5, avg20, ratio)
}
