use db::models::AgentResult;
use serde_json::json;

pub async fn send_signal_alert(
    bot_token: &str,
    chat_id: &str,
    result: &AgentResult,
) -> anyhow::Result<()> {
    if bot_token == "disabled" || chat_id == "disabled" {
        return Ok(());
    }
    let message = format!(
        "*SINYAL SCALPING - {}*\n\n*{}*\nConfidence: {}%\n\nTarget:\n- TP1: {}\n- TP2: {}\n- Stop Loss: {}\n- Risk/Reward: 1:{}\n\nTeknikal: {}\nBerita: {}\nFundamental: {}\n\n{}\n\n{} WIB",
        result.signal,
        result.ticker.clone().unwrap_or_default(),
        result.confidence.unwrap_or_default(),
        result.tp1.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string()),
        result.tp2.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string()),
        result.stop_loss.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string()),
        result.risk_reward.map(|v| v.to_string()).unwrap_or_else(|| "-".to_string()),
        result.technical_summary.clone().unwrap_or_default(),
        result.news_summary.clone().unwrap_or_default(),
        result.fundamental_summary.clone().unwrap_or_default(),
        result.final_narrative.clone().unwrap_or_default(),
        chrono::Utc::now().format("%Y-%m-%d %H:%M")
    );
    send_markdown(bot_token, chat_id, &message).await
}

pub async fn send_text(bot_token: &str, chat_id: i64, text: &str) -> anyhow::Result<()> {
    if bot_token == "disabled" {
        return Ok(());
    }
    send_markdown(bot_token, &chat_id.to_string(), text).await
}

async fn send_markdown(bot_token: &str, chat_id: &str, text: &str) -> anyhow::Result<()> {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", bot_token);
    reqwest::Client::new()
        .post(url)
        .json(&json!({
            "chat_id": chat_id,
            "text": text,
            "parse_mode": "Markdown"
        }))
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}
