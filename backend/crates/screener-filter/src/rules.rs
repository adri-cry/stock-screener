use db::models::{Fundamental, Indicator, OhlcvDaily};

pub trait Rule: Send + Sync {
    fn name(&self) -> &str;
    fn weight(&self) -> f64;
    fn evaluate(&self, ctx: &ScreenerContext) -> Option<f64>;
    fn description(&self) -> String;
}

#[derive(Debug, Clone)]
pub struct ScreenerContext {
    pub ticker: String,
    pub ohlcv: Vec<OhlcvDaily>,
    pub indicators: Indicator,
    pub fundamentals: Option<Fundamental>,
    pub recent_news_count: i64,
}

fn d(v: &Option<rust_decimal::Decimal>) -> Option<f64> {
    v.map(|x| x.to_string().parse::<f64>().unwrap_or(0.0))
}
fn close(ctx: &ScreenerContext, idx_from_end: usize) -> Option<f64> {
    ctx.ohlcv
        .get(ctx.ohlcv.len().checked_sub(1 + idx_from_end)?)
        .map(|r| r.close.to_string().parse().unwrap_or(0.0))
}
fn open(ctx: &ScreenerContext, idx_from_end: usize) -> Option<f64> {
    ctx.ohlcv
        .get(ctx.ohlcv.len().checked_sub(1 + idx_from_end)?)
        .map(|r| r.open.to_string().parse().unwrap_or(0.0))
}

macro_rules! simple_rule {
    ($name:ident, $label:expr, $weight:expr, $body:expr, $desc:expr) => {
        pub struct $name;
        impl Rule for $name {
            fn name(&self) -> &str {
                $label
            }
            fn weight(&self) -> f64 {
                $weight
            }
            fn evaluate(&self, ctx: &ScreenerContext) -> Option<f64> {
                $body(ctx)
            }
            fn description(&self) -> String {
                $desc.to_string()
            }
        }
    };
}

simple_rule!(
    VolumeSpike,
    "VolumeSpike",
    25.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.volume_ratio)
            .map(|r| {
                if r >= 3.0 {
                    1.0
                } else if r >= 2.0 {
                    0.5
                } else {
                    0.0
                }
            })
            .filter(|v| *v > 0.0)
    },
    "Volume transaksi melonjak dibanding rata-rata 5 hari"
);
simple_rule!(
    RsiOversold,
    "RsiOversold",
    20.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.rsi_14)
            .map(|r| {
                if r < 30.0 {
                    1.0
                } else if r <= 40.0 {
                    0.5
                } else {
                    0.0
                }
            })
            .filter(|v| *v > 0.0)
    },
    "RSI berada di area oversold"
);
simple_rule!(
    RsiOverbought,
    "RsiOverbought",
    15.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.rsi_14)
            .map(|r| {
                if r > 70.0 {
                    1.0
                } else if r >= 65.0 {
                    0.5
                } else {
                    0.0
                }
            })
            .filter(|v| *v > 0.0)
    },
    "RSI berada di area overbought"
);
simple_rule!(
    MacdBullishCross,
    "MacdBullishCross",
    20.0,
    |ctx: &ScreenerContext| {
        match (
            d(&ctx.indicators.macd_histogram),
            d(&ctx.indicators.macd_line),
            d(&ctx.indicators.macd_signal),
        ) {
            (Some(h), Some(l), Some(s)) if h > 0.0 && l > s => Some(1.0),
            _ => None,
        }
    },
    "Momentum MACD berubah bullish"
);
simple_rule!(
    MacdBearishCross,
    "MacdBearishCross",
    15.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.macd_histogram)
            .filter(|h| *h < 0.0)
            .map(|_| 0.8)
    },
    "Momentum MACD berubah bearish"
);
simple_rule!(
    BollingerSqueeze,
    "BollingerSqueeze",
    15.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.bb_bandwidth)
            .filter(|b| *b < 10.0)
            .map(|_| 1.0)
    },
    "Bollinger Band menyempit dan berpotensi breakout"
);
simple_rule!(
    BollingerBreakout,
    "BollingerBreakout",
    20.0,
    |ctx: &ScreenerContext| {
        match (
            close(ctx, 0),
            d(&ctx.indicators.bb_upper),
            d(&ctx.indicators.bb_lower),
        ) {
            (Some(c), Some(u), Some(l)) if c > u || c < l => Some(1.0),
            _ => None,
        }
    },
    "Harga menembus area Bollinger Band"
);
simple_rule!(
    PriceMomentum,
    "PriceMomentum",
    15.0,
    |ctx: &ScreenerContext| {
        match (close(ctx, 0), close(ctx, 1)) {
            (Some(c), Some(p)) if p > 0.0 && ((c - p) / p).abs() >= 0.03 => Some(1.0),
            _ => None,
        }
    },
    "Perubahan harga harian kuat"
);
simple_rule!(
    GapUp,
    "GapUp",
    20.0,
    |ctx: &ScreenerContext| {
        match (open(ctx, 0), close(ctx, 1)) {
            (Some(o), Some(p)) if p > 0.0 && (o - p) / p >= 0.02 => Some(1.0),
            _ => None,
        }
    },
    "Open hari ini gap up minimal dua persen"
);
simple_rule!(
    GapDown,
    "GapDown",
    20.0,
    |ctx: &ScreenerContext| {
        match (open(ctx, 0), close(ctx, 1)) {
            (Some(o), Some(p)) if p > 0.0 && (o - p) / p <= -0.02 => Some(1.0),
            _ => None,
        }
    },
    "Open hari ini gap down minimal dua persen"
);
simple_rule!(
    NearSupport,
    "NearSupport",
    15.0,
    |ctx: &ScreenerContext| {
        match (close(ctx, 0), d(&ctx.indicators.ma_50)) {
            (Some(c), Some(ma)) if ma > 0.0 && ((c - ma) / ma).abs() <= 0.01 => Some(1.0),
            _ => None,
        }
    },
    "Harga dekat area support MA50"
);
simple_rule!(
    AboveAllMA,
    "AboveAllMA",
    10.0,
    |ctx: &ScreenerContext| {
        match (
            close(ctx, 0),
            d(&ctx.indicators.ma_5),
            d(&ctx.indicators.ma_20),
            d(&ctx.indicators.ma_50),
        ) {
            (Some(c), Some(a), Some(b), Some(m)) if c > a && a > b && b > m => Some(1.0),
            _ => None,
        }
    },
    "Harga berada di atas seluruh moving average utama"
);
simple_rule!(
    ForeignBuying,
    "ForeignBuying",
    15.0,
    |ctx: &ScreenerContext| {
        let (buy, sell) = ctx
            .ohlcv
            .iter()
            .rev()
            .take(3)
            .fold((0_i64, 0_i64), |acc, row| {
                (
                    acc.0 + row.foreign_buy.unwrap_or(0),
                    acc.1 + row.foreign_sell.unwrap_or(0),
                )
            });
        if buy > sell && buy > 0 {
            Some(0.8)
        } else {
            None
        }
    },
    "Akumulasi asing lebih besar daripada distribusi"
);
simple_rule!(
    NewsActivity,
    "NewsActivity",
    10.0,
    |ctx: &ScreenerContext| {
        if ctx.recent_news_count > 0 {
            Some((ctx.recent_news_count as f64 / 3.0).clamp(0.5, 1.0))
        } else {
            None
        }
    },
    "Ada aktivitas berita terbaru"
);
simple_rule!(
    StochasticOversold,
    "StochasticOversold",
    15.0,
    |ctx: &ScreenerContext| {
        d(&ctx.indicators.stoch_k)
            .filter(|k| *k < 20.0)
            .map(|_| 1.0)
    },
    "Stochastic berada di area oversold"
);

pub fn default_rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(VolumeSpike),
        Box::new(RsiOversold),
        Box::new(RsiOverbought),
        Box::new(MacdBullishCross),
        Box::new(MacdBearishCross),
        Box::new(BollingerSqueeze),
        Box::new(BollingerBreakout),
        Box::new(PriceMomentum),
        Box::new(GapUp),
        Box::new(GapDown),
        Box::new(NearSupport),
        Box::new(AboveAllMA),
        Box::new(ForeignBuying),
        Box::new(NewsActivity),
        Box::new(StochasticOversold),
    ]
}
