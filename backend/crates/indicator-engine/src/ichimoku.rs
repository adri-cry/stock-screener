use crate::types::Candle;

pub fn ichimoku(candles: &[Candle], tenkan_period: usize, kijun_period: usize, senkou_period: usize) -> Option<(f64, f64, f64, f64, f64)> {
    if candles.len() < tenkan_period.max(kijun_period).max(senkou_period) {
        return None;
    }

    let last_idx = candles.len() - 1;

    let tenkan = {
        let mut max_h = f64::NEG_INFINITY;
        let mut min_l = f64::INFINITY;
        for i in 0..tenkan_period {
            let c = &candles[last_idx - i];
            max_h = max_h.max(c.high);
            min_l = min_l.min(c.low);
        }
        (max_h + min_l) / 2.0
    };

    let kijun = {
        let mut max_h = f64::NEG_INFINITY;
        let mut min_l = f64::INFINITY;
        for i in 0..kijun_period {
            let c = &candles[last_idx - i];
            max_h = max_h.max(c.high);
            min_l = min_l.min(c.low);
        }
        (max_h + min_l) / 2.0
    };

    let senkou_a = (tenkan + kijun) / 2.0;

    let senkou_b = {
        let mut max_h = f64::NEG_INFINITY;
        let mut min_l = f64::INFINITY;
        for i in 0..senkou_period {
            let c = &candles[last_idx - i];
            max_h = max_h.max(c.high);
            min_l = min_l.min(c.low);
        }
        (max_h + min_l) / 2.0
    };

    let chikou = candles[last_idx].close;

    Some((tenkan, kijun, senkou_a, senkou_b, chikou))
}