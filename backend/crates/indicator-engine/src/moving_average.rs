pub fn sma(prices: &[f64], period: usize) -> Option<f64> {
    if prices.len() < period || period == 0 {
        return None;
    }
    let slice = &prices[prices.len() - period..];
    Some(slice.iter().sum::<f64>() / period as f64)
}

pub fn ema(prices: &[f64], period: usize) -> Option<f64> {
    if prices.len() < period || period == 0 {
        return None;
    }
    let seed = prices[..period].iter().sum::<f64>() / period as f64;
    let k = 2.0 / (period as f64 + 1.0);
    Some(
        prices[period..]
            .iter()
            .fold(seed, |prev, price| price * k + prev * (1.0 - k)),
    )
}

pub fn ema_series(prices: &[f64], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; prices.len()];
    if prices.len() < period || period == 0 {
        return out;
    }
    let mut current = prices[..period].iter().sum::<f64>() / period as f64;
    out[period - 1] = Some(current);
    let k = 2.0 / (period as f64 + 1.0);
    for i in period..prices.len() {
        current = prices[i] * k + current * (1.0 - k);
        out[i] = Some(current);
    }
    out
}
