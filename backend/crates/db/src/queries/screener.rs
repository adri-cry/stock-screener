use crate::models::ScreenerQueue;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgPool;

pub async fn enqueue_for_analysis(
    pool: &PgPool,
    ticker: &str,
    score: Decimal,
    rules: Value,
) -> Result<ScreenerQueue, sqlx::Error> {
    sqlx::query_as::<_, ScreenerQueue>(
        "INSERT INTO screener_queue (ticker,score,triggered_rules,status) VALUES ($1,$2,$3,'pending') RETURNING *"
    )
    .bind(ticker.to_uppercase()).bind(score).bind(rules).fetch_one(pool).await
}

pub async fn get_pending_queue(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<ScreenerQueue>, sqlx::Error> {
    sqlx::query_as::<_, ScreenerQueue>("SELECT * FROM screener_queue WHERE status='pending' ORDER BY score DESC NULLS LAST, queued_at ASC LIMIT $1")
        .bind(limit).fetch_all(pool).await
}

pub async fn mark_queue_processing(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE screener_queue SET status='processing' WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await
        .map(|_| ())
}
pub async fn mark_queue_done(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE screener_queue SET status='done', processed_at=NOW() WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await
        .map(|_| ())
}
pub async fn mark_queue_failed(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE screener_queue SET status='failed', processed_at=NOW() WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await
        .map(|_| ())
}
