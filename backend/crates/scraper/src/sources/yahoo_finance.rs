use crate::{client::Result, client::ScraperClient, OhlcvRaw};
use chrono::{TimeZone, Utc};
use serde_json::Value;

pub async fn fetch_ohlcv(client: &ScraperClient, ticker: &str) -> Result<Vec<OhlcvRaw>> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}.JK?interval=1d&range=6mo",
        ticker.to_uppercase()
    );
    let body = client.get(&url).await?;
    let json: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    let result = json
        .pointer("/chart/result/0")
        .cloned()
        .unwrap_or(Value::Null);
    let timestamps = result
        .get("timestamp")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let quote = result
        .pointer("/indicators/quote/0")
        .cloned()
        .unwrap_or(Value::Null);
    let adj = result
        .pointer("/indicators/adjclose/0/adjclose")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let read = |name: &str| {
        quote
            .get(name)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let opens = read("open");
    let highs = read("high");
    let lows = read("low");
    let closes = read("close");
    let volumes = read("volume");
    let mut rows = Vec::new();
    for i in 0..timestamps.len() {
        let ts = timestamps.get(i).and_then(|v| v.as_i64());
        let open = opens.get(i).and_then(|v| v.as_f64());
        let high = highs.get(i).and_then(|v| v.as_f64());
        let low = lows.get(i).and_then(|v| v.as_f64());
        let close = closes.get(i).and_then(|v| v.as_f64());
        let volume = volumes.get(i).and_then(|v| v.as_i64());
        if let (Some(ts), Some(open), Some(high), Some(low), Some(close), Some(volume)) =
            (ts, open, high, low, close, volume)
        {
            if let Some(dt) = Utc.timestamp_opt(ts, 0).single() {
                rows.push(OhlcvRaw {
                    date: dt.date_naive(),
                    open,
                    high,
                    low,
                    close,
                    volume,
                    adjusted_close: adj.get(i).and_then(|v| v.as_f64()),
                });
            }
        }
    }
    Ok(rows)
}
