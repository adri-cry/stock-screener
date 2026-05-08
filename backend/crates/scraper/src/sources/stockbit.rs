use crate::{client::Result, client::ScraperClient};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockbitSummary {
    pub ticker: String,
    pub market_cap: Option<i64>,
    pub foreign_buy: Option<i64>,
    pub foreign_sell: Option<i64>,
    pub traded_value: Option<i64>,
}

fn parse_number(text: &str) -> Option<i64> {
    let cleaned: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    cleaned.parse::<i64>().ok()
}

pub async fn fetch_summary(client: &ScraperClient, ticker: &str) -> Result<StockbitSummary> {
    let url = format!("https://stockbit.com/symbol/{}", ticker.to_uppercase());
    let html = client.get(&url).await.unwrap_or_default();
    Ok(StockbitSummary {
        ticker: ticker.to_uppercase(),
        market_cap: html
            .find("Market Cap")
            .and_then(|idx| parse_number(&html[idx..html.len().min(idx + 200)])),
        foreign_buy: html
            .find("Foreign Buy")
            .and_then(|idx| parse_number(&html[idx..html.len().min(idx + 200)])),
        foreign_sell: html
            .find("Foreign Sell")
            .and_then(|idx| parse_number(&html[idx..html.len().min(idx + 200)])),
        traded_value: html
            .find("Value")
            .and_then(|idx| parse_number(&html[idx..html.len().min(idx + 200)])),
    })
}
