use crate::moving_average::sma;

pub fn bollinger(
    prices: &[f64],
    period: usize,
    multiplier: f64,
) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    if prices.len() < period || period == 0 {
        return (None, None, None, None);
    }
    let middle = match sma(prices, period) {
        Some(v) => v,
        None => return (None, None, None, None),
    };
    let slice = &prices[prices.len() - period..];
    let variance = slice.iter().map(|p| (p - middle).powi(2)).sum::<f64>() / period as f64;
    let stddev = variance.sqrt();
    let upper = middle + multiplier * stddev;
    let lower = middle - multiplier * stddev;
    let bandwidth = if middle.abs() > f64::EPSILON {
        (upper - lower) / middle * 100.0
    } else {
        0.0
    };
    (Some(upper), Some(middle), Some(lower), Some(bandwidth))
}
