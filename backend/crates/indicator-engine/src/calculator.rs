use crate::atr::atr;
use crate::bollinger::bollinger;
use crate::ichimoku::ichimoku;
use crate::adx::adx;
use crate::cci::cci;
use crate::macd::macd;
use crate::moving_average::sma;
use crate::rsi::rsi;
use crate::stochastic::stochastic;
use crate::types::{Candle, IndicatorSet};
use crate::volume::volume_stats;
use crate::williams_r::williams_r;

pub fn calculate_all(candles: &[Candle]) -> IndicatorSet {
    if candles.len() < 60 {
        return IndicatorSet::default();
    }
    let closes: Vec<f64> = candles.iter().map(|c| c.close).collect();
    let macd = macd(&closes);
    let (bb_upper, bb_middle, bb_lower, bb_bandwidth) = bollinger(&closes, 20, 2.0);
    let (volume_avg_5, volume_avg_20, volume_ratio) = volume_stats(candles);
    let (stoch_k, stoch_d) = stochastic(candles, 14, 3);
    let ichimoku_vals = ichimoku(candles, 9, 26, 52);
    IndicatorSet {
        rsi_14: rsi(&closes, 14),
        macd_line: macd.line,
        macd_signal: macd.signal,
        macd_histogram: macd.histogram,
        bb_upper,
        bb_middle,
        bb_lower,
        bb_bandwidth,
        ma_5: sma(&closes, 5),
        ma_20: sma(&closes, 20),
        ma_50: sma(&closes, 50),
        ema_12: macd.ema_12,
        ema_26: macd.ema_26,
        volume_avg_5,
        volume_avg_20,
        volume_ratio,
        atr_14: atr(candles, 14),
        stoch_k,
        stoch_d,
        ichimoku_tenkan: ichimoku_vals.as_ref().map(|(t, _, _, _, _)| *t),
        ichimoku_kijun: ichimoku_vals.as_ref().map(|(_, k, _, _, _)| *k),
        ichimoku_senkou_a: ichimoku_vals.as_ref().map(|(_, _, sa, _, _)| *sa),
        ichimoku_senkou_b: ichimoku_vals.as_ref().map(|(_, _, _, sb, _)| *sb),
        ichimoku_chikou: ichimoku_vals.as_ref().map(|(_, _, _, _, _, c)| *c),
        adx: adx(candles, 14),
        cci: cci(candles, 20),
        williams_r: williams_r(candles, 14),
    }
}
