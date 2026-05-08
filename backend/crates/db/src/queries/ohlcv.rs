use crate::models::OhlcvDaily;
use sqlx::PgPool;

pub async fn insert_ohlcv(pool: &PgPool, data: &OhlcvDaily) -> Result<OhlcvDaily, sqlx::Error> {
    sqlx::query_as::<_, OhlcvDaily>(
        "INSERT INTO ohlcv_daily (ticker,date,open,high,low,close,volume,value,freq,foreign_buy,foreign_sell)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
         ON CONFLICT (ticker,date) DO UPDATE SET open=EXCLUDED.open, high=EXCLUDED.high, low=EXCLUDED.low,
         close=EXCLUDED.close, volume=EXCLUDED.volume, value=EXCLUDED.value, freq=EXCLUDED.freq,
         foreign_buy=EXCLUDED.foreign_buy, foreign_sell=EXCLUDED.foreign_sell
         RETURNING *"
    )
    .bind(&data.ticker)
    .bind(data.date)
    .bind(data.open)
    .bind(data.high)
    .bind(data.low)
    .bind(data.close)
    .bind(data.volume)
    .bind(data.value)
    .bind(data.freq)
    .bind(data.foreign_buy)
    .bind(data.foreign_sell)
    .fetch_one(pool)
    .await
}

pub async fn get_ohlcv_range(
    pool: &PgPool,
    ticker: &str,
    days: i64,
) -> Result<Vec<OhlcvDaily>, sqlx::Error> {
    sqlx::query_as::<_, OhlcvDaily>(
        "SELECT * FROM ohlcv_daily WHERE ticker = $1 ORDER BY date DESC LIMIT $2",
    )
    .bind(ticker.to_uppercase())
    .bind(days)
    .fetch_all(pool)
    .await
}

pub async fn get_latest_ohlcv(
    pool: &PgPool,
    ticker: &str,
) -> Result<Option<OhlcvDaily>, sqlx::Error> {
    sqlx::query_as::<_, OhlcvDaily>(
        "SELECT * FROM ohlcv_daily WHERE ticker = $1 ORDER BY date DESC LIMIT 1",
    )
    .bind(ticker.to_uppercase())
    .fetch_optional(pool)
    .await
}

pub async fn batch_insert_ohlcv(pool: &PgPool, rows: Vec<OhlcvDaily>) -> Result<(), sqlx::Error> {
    for row in rows {
        insert_ohlcv(pool, &row).await?;
    }
    Ok(())
}
