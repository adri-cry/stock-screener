use crate::models::Indicator;
use sqlx::PgPool;

pub async fn upsert_indicators(pool: &PgPool, i: &Indicator) -> Result<Indicator, sqlx::Error> {
    sqlx::query_as::<_, Indicator>(
        "INSERT INTO indicators (ticker,date,rsi_14,macd_line,macd_signal,macd_histogram,bb_upper,bb_middle,bb_lower,bb_bandwidth,ma_5,ma_20,ma_50,ema_12,ema_26,volume_avg_5,volume_avg_20,volume_ratio,atr_14,stoch_k,stoch_d)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21)
         ON CONFLICT (ticker,date) DO UPDATE SET rsi_14=EXCLUDED.rsi_14, macd_line=EXCLUDED.macd_line, macd_signal=EXCLUDED.macd_signal,
         macd_histogram=EXCLUDED.macd_histogram, bb_upper=EXCLUDED.bb_upper, bb_middle=EXCLUDED.bb_middle, bb_lower=EXCLUDED.bb_lower,
         bb_bandwidth=EXCLUDED.bb_bandwidth, ma_5=EXCLUDED.ma_5, ma_20=EXCLUDED.ma_20, ma_50=EXCLUDED.ma_50, ema_12=EXCLUDED.ema_12,
         ema_26=EXCLUDED.ema_26, volume_avg_5=EXCLUDED.volume_avg_5, volume_avg_20=EXCLUDED.volume_avg_20, volume_ratio=EXCLUDED.volume_ratio,
         atr_14=EXCLUDED.atr_14, stoch_k=EXCLUDED.stoch_k, stoch_d=EXCLUDED.stoch_d
         RETURNING *"
    )
    .bind(&i.ticker).bind(i.date).bind(i.rsi_14).bind(i.macd_line).bind(i.macd_signal).bind(i.macd_histogram)
    .bind(i.bb_upper).bind(i.bb_middle).bind(i.bb_lower).bind(i.bb_bandwidth).bind(i.ma_5).bind(i.ma_20).bind(i.ma_50)
    .bind(i.ema_12).bind(i.ema_26).bind(i.volume_avg_5).bind(i.volume_avg_20).bind(i.volume_ratio).bind(i.atr_14)
    .bind(i.stoch_k).bind(i.stoch_d).fetch_one(pool).await
}

pub async fn get_latest_indicators(
    pool: &PgPool,
    ticker: &str,
) -> Result<Option<Indicator>, sqlx::Error> {
    sqlx::query_as::<_, Indicator>(
        "SELECT * FROM indicators WHERE ticker = $1 ORDER BY date DESC LIMIT 1",
    )
    .bind(ticker.to_uppercase())
    .fetch_optional(pool)
    .await
}

pub async fn get_indicators_range(
    pool: &PgPool,
    ticker: &str,
    days: i64,
) -> Result<Vec<Indicator>, sqlx::Error> {
    sqlx::query_as::<_, Indicator>(
        "SELECT * FROM indicators WHERE ticker = $1 ORDER BY date DESC LIMIT $2",
    )
    .bind(ticker.to_uppercase())
    .bind(days)
    .fetch_all(pool)
    .await
}
