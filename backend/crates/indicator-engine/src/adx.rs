use crate::types::Candle;

pub fn adx(candles: &[Candle], period: usize) -> Option<f64> {
    if candles.len() < period + 1 {
        return None;
    }

    let mut plus_dm: Vec<f64> = Vec::with_capacity(candles.len() - 1);
    let mut minus_dm: Vec<f64> = Vec::with_capacity(candles.len() - 1);
    let mut tr: Vec<f64> = Vec::with_capacity(candles.len() - 1);

    for i in 1..candles.len() {
        let curr = &candles[i];
        let prev = &candles[i - 1];

        let up = curr.high - prev.high;
        let down = prev.low - curr.low;

        plus_dm.push(if up > down && up > 0.0 { up } else { 0.0 });
        minus_dm.push(if down > up && down > 0.0 { down } else { 0.0 });

        let h_l = (curr.high - curr.low).abs();
        let h_c = (curr.high - prev.close).abs();
        let l_c = (curr.low - prev.close).abs();
        tr.push(h_l.max(h_c).max(l_c));
    }

    let mut sum_tr = 0.0;
    let mut sum_plus_dm = 0.0;
    let mut sum_minus_dm = 0.0;

    for i in 0..period {
        sum_tr += tr[i];
        sum_plus_dm += plus_dm[i];
        sum_minus_dm += minus_dm[i];
    }

    let mut plus_di = 0.0;
    let mut minus_di = 0.0;
    let mut dx = 0.0;

    for i in period..candles.len() - 1 {
        sum_tr = sum_tr - sum_tr / period as f64 + tr[i];
        sum_plus_dm = sum_plus_dm - sum_plus_dm / period as f64 + plus_dm[i];
        sum_minus_dm = sum_minus_dm - sum_minus_dm / period as f64 + minus_dm[i];

        if sum_tr > 0.0 {
            plus_di = (sum_plus_dm / sum_tr) * 100.0;
            minus_di = (sum_minus_dm / sum_tr) * 100.0;
        }

        let di_sum = plus_di + minus_di;
        if di_sum > 0.0 {
            dx = ((plus_di - minus_di).abs() / di_sum) * 100.0;
        }
    }

    Some(dx)
}