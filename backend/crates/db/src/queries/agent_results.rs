use crate::models::AgentResult;
use chrono::Utc;
use sqlx::PgPool;

pub async fn save_agent_result(pool: &PgPool, r: &AgentResult) -> Result<AgentResult, sqlx::Error> {
    sqlx::query_as::<_, AgentResult>(
        "INSERT INTO agent_results (ticker,analysis_date,signal,confidence,tp1,tp2,stop_loss,risk_reward,technical_summary,news_summary,fundamental_summary,final_narrative,raw_technical_json,raw_news_json,raw_fundamental_json)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)
         RETURNING *"
    )
    .bind(&r.ticker).bind(r.analysis_date).bind(&r.signal).bind(r.confidence).bind(r.tp1).bind(r.tp2).bind(r.stop_loss)
    .bind(r.risk_reward).bind(&r.technical_summary).bind(&r.news_summary).bind(&r.fundamental_summary).bind(&r.final_narrative)
    .bind(&r.raw_technical_json).bind(&r.raw_news_json).bind(&r.raw_fundamental_json).fetch_one(pool).await
}

pub async fn get_latest_results(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<AgentResult>, sqlx::Error> {
    sqlx::query_as::<_, AgentResult>(
        "SELECT * FROM agent_results ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_result_for_ticker(
    pool: &PgPool,
    ticker: &str,
) -> Result<Option<AgentResult>, sqlx::Error> {
    sqlx::query_as::<_, AgentResult>("SELECT * FROM agent_results WHERE ticker=$1 ORDER BY analysis_date DESC, created_at DESC LIMIT 1")
        .bind(ticker.to_uppercase()).fetch_optional(pool).await
}

pub async fn get_buy_signals_today(pool: &PgPool) -> Result<Vec<AgentResult>, sqlx::Error> {
    let today = Utc::now().date_naive();
    sqlx::query_as::<_, AgentResult>("SELECT * FROM agent_results WHERE analysis_date=$1 AND signal IN ('BUY','STRONG_BUY') ORDER BY confidence DESC NULLS LAST")
        .bind(today).fetch_all(pool).await
}
