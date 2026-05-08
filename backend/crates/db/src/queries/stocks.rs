use crate::models::Stock;
use sqlx::PgPool;

pub async fn get_all_active_stocks(pool: &PgPool) -> Result<Vec<Stock>, sqlx::Error> {
    sqlx::query_as::<_, Stock>(
        "SELECT * FROM stocks WHERE COALESCE(is_active, true) = true ORDER BY ticker",
    )
    .fetch_all(pool)
    .await
}

pub async fn get_stock_by_ticker(
    pool: &PgPool,
    ticker: &str,
) -> Result<Option<Stock>, sqlx::Error> {
    sqlx::query_as::<_, Stock>("SELECT * FROM stocks WHERE ticker = $1")
        .bind(ticker.to_uppercase())
        .fetch_optional(pool)
        .await
}

pub async fn upsert_stock(pool: &PgPool, stock: &Stock) -> Result<Stock, sqlx::Error> {
    sqlx::query_as::<_, Stock>(
        "INSERT INTO stocks (ticker, name, sector, subsector, market_cap, listing_date, is_active)
         VALUES ($1,$2,$3,$4,$5,$6,$7)
         ON CONFLICT (ticker) DO UPDATE SET
         name = EXCLUDED.name, sector = EXCLUDED.sector, subsector = EXCLUDED.subsector,
         market_cap = EXCLUDED.market_cap, listing_date = EXCLUDED.listing_date,
         is_active = EXCLUDED.is_active, updated_at = NOW()
         RETURNING *",
    )
    .bind(stock.ticker.to_uppercase())
    .bind(&stock.name)
    .bind(&stock.sector)
    .bind(&stock.subsector)
    .bind(stock.market_cap)
    .bind(stock.listing_date)
    .bind(stock.is_active)
    .fetch_one(pool)
    .await
}
