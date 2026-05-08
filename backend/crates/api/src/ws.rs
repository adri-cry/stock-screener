use axum::{
    extract::{
        ws::{Message, WebSocket},
        WebSocketUpgrade,
    },
    response::IntoResponse,
    Extension,
};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::state::AppState;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Extension(state): Extension<Arc<AppState>>,
) -> IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: tokio_tungstenite::WebSocketStream<tokio_tungstenite:: tungstenite::WebSocket>, state: Arc<AppState>) {
    let (mut write, mut read) = socket.split();
    let (tx, _rx) = broadcast::channel::<String>(100);
    
    let tx_clone = tx.clone();
    tokio::spawn(async move {
        while let Some(msg) = read.next().await {
            if let Ok(msg) = msg {
                if let Message::Text(text) = msg {
                    if let Err(e) = tx_clone.send(text.to_string()) {
                        tracing::error!(error = %e, "Failed to broadcast message");
                    }
                }
            }
        }
    });

    let mut rx = tx.subscribe();
    tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if write.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });
}

pub async fn broadcast_price(ticker: &str, price: f64, change: f64) {
    let msg = serde_json::json!({
        "ticker": ticker,
        "price": price,
        "change": change,
        "timestamp": chrono::Utc::now().to_rfc3339()
    }).to_string();
    
    // This would be called from the scraper when new price data is fetched
    tracing::info!(ticker = ticker, price = price, "Broadcasting price update");
}