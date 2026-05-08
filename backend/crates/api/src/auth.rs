use crate::{error::ApiError, state::AppState};
use axum::{extract::State, http::HeaderMap, Json};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub plan: String,
    pub exp: usize,
}

fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<AuthRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !payload.email.contains('@') || payload.password.len() < 8 {
        return Err(ApiError::bad_request(
            "email harus valid dan password minimal 8 karakter",
        ));
    }
    let password_hash =
        hash(payload.password, DEFAULT_COST).map_err(|e| ApiError::internal(e.to_string()))?;
    let user = sqlx::query_as::<_, db::models::User>(
        "INSERT INTO users (email,password_hash) VALUES ($1,$2) RETURNING *",
    )
    .bind(payload.email.to_lowercase())
    .bind(password_hash)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(
        json!({ "id": user.id, "email": user.email, "plan": user.plan.unwrap_or_else(|| "free".to_string()) }),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let user = sqlx::query_as::<_, db::models::User>("SELECT * FROM users WHERE email=$1")
        .bind(payload.email.to_lowercase())
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::unauthorized("email atau password salah"))?;
    let ok = verify(payload.password, &user.password_hash)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    if !ok {
        return Err(ApiError::unauthorized("email atau password salah"));
    }
    let plan = user.plan.clone().unwrap_or_else(|| "free".to_string());
    let exp_dt = Utc::now() + Duration::hours(state.config.jwt_expiry_hours);
    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        plan: plan.clone(),
        exp: exp_dt.timestamp() as usize,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    )
    .map_err(|e| ApiError::internal(e.to_string()))?;
    sqlx::query("INSERT INTO sessions (user_id,token_hash,expires_at) VALUES ($1,$2,$3)")
        .bind(user.id)
        .bind(token_hash(&token))
        .bind(exp_dt)
        .execute(&state.pool)
        .await?;
    Ok(Json(
        json!({ "token": token, "user": { "id": user.id, "email": user.email, "plan": plan } }),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let token = bearer(&headers).ok_or_else(|| ApiError::unauthorized("token tidak ada"))?;
    sqlx::query("DELETE FROM sessions WHERE token_hash=$1")
        .bind(token_hash(&token))
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(|s| s.to_string())
}

pub async fn current_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(Uuid, String), ApiError> {
    let token = bearer(headers).ok_or_else(|| ApiError::unauthorized("token tidak ada"))?;
    let data = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| ApiError::unauthorized("token tidak valid"))?;
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT user_id FROM sessions WHERE token_hash=$1 AND expires_at > NOW()")
            .bind(token_hash(&token))
            .fetch_optional(&state.pool)
            .await?;
    let user_id = exists
        .map(|v| v.0)
        .ok_or_else(|| ApiError::unauthorized("session tidak aktif"))?;
    Ok((user_id, data.claims.plan))
}
