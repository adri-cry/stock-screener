use crate::{auth, error::ApiError, state::AppState};
use agent::{ollama::OllamaClient, AgentPipeline};
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use db::queries::{agent_results, fundamentals, indicators, news, ohlcv, stocks};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct PageParams {
    pub signal: Option<String>,
    pub limit: Option<i64>,
    pub page: Option<i64>,
}

pub async fn screener(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<PageParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let plan = auth::current_user(&state, &headers)
        .await
        .map(|(_, p)| p)
        .unwrap_or_else(|_| "free".to_string());
    let base_limit = params.limit.unwrap_or(20).clamp(1, 100);
    let limit = if plan == "free" {
        base_limit.min(5)
    } else {
        base_limit
    };
    let page = params.page.unwrap_or(1).max(1);
    let offset = (page - 1) * limit;
    let mut sql = "SELECT * FROM agent_results".to_string();
    if params.signal.is_some() {
        sql.push_str(" WHERE signal=$1");
    }
    sql.push_str(" ORDER BY created_at DESC LIMIT ");
    sql.push_str(&limit.to_string());
    sql.push_str(" OFFSET ");
    sql.push_str(&offset.to_string());
    let rows = if let Some(signal) = params.signal {
        sqlx::query_as::<_, db::models::AgentResult>(&sql)
            .bind(signal)
            .fetch_all(&state.pool)
            .await?
    } else {
        sqlx::query_as::<_, db::models::AgentResult>(&sql)
            .fetch_all(&state.pool)
            .await?
    };
    Ok(Json(
        json!({ "data": rows, "plan": plan, "page": page, "limit": limit }),
    ))
}

pub async fn signals(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": agent_results::get_buy_signals_today(&state.pool).await? }),
    ))
}

pub async fn stocks_all(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": stocks::get_all_active_stocks(&state.pool).await? }),
    ))
}

pub async fn stock_detail(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let stock = stocks::get_stock_by_ticker(&state.pool, &ticker)
        .await?
        .ok_or_else(|| ApiError::not_found("ticker tidak ditemukan"))?;
    Ok(Json(json!({ "data": stock })))
}

#[derive(Debug, Deserialize)]
pub struct Days {
    pub days: Option<i64>,
}

pub async fn stock_ohlcv(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
    Query(q): Query<Days>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let days = q.days.unwrap_or(30).clamp(1, 365);
    let mut rows = ohlcv::get_ohlcv_range(&state.pool, &ticker, days).await?;
    rows.sort_by_key(|r| r.date);
    Ok(Json(json!({ "data": rows })))
}

pub async fn stock_indicators(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": indicators::get_latest_indicators(&state.pool, &ticker).await? }),
    ))
}
pub async fn stock_analysis(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": agent_results::get_result_for_ticker(&state.pool, &ticker).await? }),
    ))
}
pub async fn stock_news(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": news::get_articles_for_ticker(&state.pool, &ticker, 10).await? }),
    ))
}
pub async fn stock_fundamental(
    State(state): State<AppState>,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(
        json!({ "data": fundamentals::get_latest_fundamental(&state.pool, &ticker).await? }),
    ))
}

pub async fn trigger_analysis(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (_, plan) = auth::current_user(&state, &headers).await?;
    if plan == "free" {
        return Err(ApiError::forbidden(
            "analisis manual perlu akun pro atau premium",
        ));
    }
    let ollama = OllamaClient::new(&state.config.ollama_base_url, &state.config.ollama_model);
    let pipeline = AgentPipeline::new(ollama, state.pool.clone());
    Ok(Json(
        json!({ "data": pipeline.analyze_ticker(&ticker).await? }),
    ))
}

pub async fn watchlist_get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (user_id, _) = auth::current_user(&state, &headers).await?;
    let rows = sqlx::query_as::<_, db::models::Watchlist>(
        "SELECT * FROM watchlists WHERE user_id=$1 ORDER BY added_at DESC",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "data": rows })))
}
pub async fn watchlist_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (user_id, _) = auth::current_user(&state, &headers).await?;
    let row = sqlx::query_as::<_, db::models::Watchlist>("INSERT INTO watchlists (user_id,ticker) VALUES ($1,$2) ON CONFLICT (user_id,ticker) DO UPDATE SET added_at=NOW() RETURNING *")
        .bind(user_id).bind(ticker.to_uppercase()).fetch_one(&state.pool).await?;
    Ok(Json(json!({ "data": row })))
}
pub async fn watchlist_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ticker): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (user_id, _) = auth::current_user(&state, &headers).await?;
    sqlx::query("DELETE FROM watchlists WHERE user_id=$1 AND ticker=$2")
        .bind(user_id)
        .bind(ticker.to_uppercase())
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn admin_scrape_ohlcv(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let client = screener_scraper::ScraperClient::new(state.config.rate_limit_delay_ms)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let coordinator = screener_scraper::ScrapingCoordinator::new(
        client,
        state.pool.clone(),
        state.config.max_concurrent_scrapes,
    );
    tokio::spawn(async move {
        let _ = coordinator.run_ohlcv_cycle().await;
    });
    Ok(Json(json!({ "queued": true })))
}
pub async fn admin_scrape_news(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let client = screener_scraper::ScraperClient::new(state.config.rate_limit_delay_ms)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let coordinator = screener_scraper::ScrapingCoordinator::new(
        client,
        state.pool.clone(),
        state.config.max_concurrent_scrapes,
    );
    tokio::spawn(async move {
        let _ = coordinator.run_news_cycle().await;
    });
    Ok(Json(json!({ "queued": true })))
}
pub async fn admin_queue(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let rows = db::queries::screener::get_pending_queue(&state.pool, 100).await?;
    Ok(Json(json!({ "data": rows })))
}

#[derive(Debug, Deserialize)]
pub struct TelegramUpdate {
    pub message: Option<TelegramMessage>,
}

#[derive(Debug, Deserialize)]
pub struct TelegramMessage {
    pub chat: TelegramChat,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TelegramChat {
    pub id: i64,
}

pub async fn telegram_webhook(
    State(state): State<AppState>,
    Json(update): Json<TelegramUpdate>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let Some(message) = update.message else {
        return Ok(Json(json!({ "ok": true, "ignored": true })));
    };
    let text = message.text.unwrap_or_default();
    let reply = if text.trim().eq_ignore_ascii_case("/start") {
        "IDX Scalper aktif. Kirim /signals untuk melihat sinyal BUY hari ini.".to_string()
    } else if text.trim().eq_ignore_ascii_case("/signals") {
        let rows = agent_results::get_buy_signals_today(&state.pool).await?;
        if rows.is_empty() {
            "Belum ada sinyal BUY/STRONG_BUY hari ini.".to_string()
        } else {
            rows.iter()
                .take(10)
                .map(|r| {
                    format!(
                        "*{}* {} confidence {}% TP1 {} SL {}",
                        r.ticker.clone().unwrap_or_default(),
                        r.signal,
                        r.confidence.unwrap_or_default(),
                        r.tp1
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        r.stop_loss
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string())
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    } else {
        "Command tersedia: /signals".to_string()
    };
    crate::telegram::send_text(&state.config.telegram_bot_token, message.chat.id, &reply)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}
