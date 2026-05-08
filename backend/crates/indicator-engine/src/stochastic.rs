use crate::moving_average::sma;
use crate::types::Candle;

pub fn stochastic(
    candles: &[Candle],
    k_period: usize,
    d_period: usize,
) -> (Option<f64>, Option<f64>) {
    if candles.len() < k_period + d_period - 1 || k_period == 0 || d_period == 0 {
        return (None, None);
    }
    let mut k_values = Vec::new();
    for end in k_period..=candles.len() {
        let window = &candles[end - k_period..end];
        let highest = window.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = window.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let close = window.last().map(|c| c.close).unwrap_or(0.0);
        let k = if (highest - lowest).abs() < f64::EPSILON {
            50.0
        } else {
            (close - lowest) / (highest - lowest) * 100.0
        };
        k_values.push(k);
    }
    let k = k_values.last().copied();
    let d = sma(&k_values, d_period);
    (k, d)
}
