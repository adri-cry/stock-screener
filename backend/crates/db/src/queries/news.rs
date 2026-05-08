use crate::models::NewsArticle;
use rust_decimal::Decimal;
use sqlx::PgPool;

pub async fn insert_article(pool: &PgPool, a: &NewsArticle) -> Result<NewsArticle, sqlx::Error> {
    sqlx::query_as::<_, NewsArticle>(
        "INSERT INTO news_articles (ticker,title,summary,url,source,published_at,sentiment,sentiment_score,is_processed)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
         ON CONFLICT (url) DO UPDATE SET title=EXCLUDED.title, summary=EXCLUDED.summary
         RETURNING *"
    )
    .bind(&a.ticker).bind(&a.title).bind(&a.summary).bind(&a.url).bind(&a.source).bind(a.published_at)
    .bind(&a.sentiment).bind(a.sentiment_score).bind(a.is_processed).fetch_one(pool).await
}

pub async fn get_unprocessed_articles(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<NewsArticle>, sqlx::Error> {
    sqlx::query_as::<_, NewsArticle>("SELECT * FROM news_articles WHERE COALESCE(is_processed,false)=false ORDER BY created_at ASC LIMIT $1")
        .bind(limit).fetch_all(pool).await
}

pub async fn mark_article_processed(
    pool: &PgPool,
    id: i64,
    sentiment: &str,
    score: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE news_articles SET is_processed=true, sentiment=$2, sentiment_score=$3 WHERE id=$1",
    )
    .bind(id)
    .bind(sentiment)
    .bind(score)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn get_articles_for_ticker(
    pool: &PgPool,
    ticker: &str,
    limit: i64,
) -> Result<Vec<NewsArticle>, sqlx::Error> {
    sqlx::query_as::<_, NewsArticle>("SELECT * FROM news_articles WHERE ticker = $1 ORDER BY published_at DESC NULLS LAST, created_at DESC LIMIT $2")
        .bind(ticker.to_uppercase()).bind(limit).fetch_all(pool).await
}

pub async fn get_recent_market_news(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<NewsArticle>, sqlx::Error> {
    sqlx::query_as::<_, NewsArticle>("SELECT * FROM news_articles WHERE ticker IS NULL ORDER BY published_at DESC NULLS LAST, created_at DESC LIMIT $1")
        .bind(limit).fetch_all(pool).await
}
