use crate::{client::Result, client::ScraperClient, NewsRaw};
use quick_xml::de::from_str;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Rss {
    channel: Channel,
}
#[derive(Debug, Deserialize)]
struct Channel {
    #[serde(default)]
    item: Vec<Item>,
}
#[derive(Debug, Deserialize)]
struct Item {
    title: String,
    link: String,
    #[serde(default)]
    description: Option<String>,
}

pub async fn fetch_market_news(client: &ScraperClient, limit: usize) -> Result<Vec<NewsRaw>> {
    let body = client
        .get("https://www.cnbcindonesia.com/market/rss")
        .await?;
    let rss: Rss = from_str(&body).unwrap_or(Rss {
        channel: Channel { item: Vec::new() },
    });
    Ok(rss
        .channel
        .item
        .into_iter()
        .take(limit)
        .map(|i| NewsRaw {
            ticker: None,
            title: i.title,
            summary: i.description,
            url: i.link,
            source: "cnbc_id".to_string(),
            published_at: None,
        })
        .collect())
}
