use crate::{
    client::ScraperClient,
    client::{Result, ScraperError},
    NewsRaw,
};
use html_scraper::{Html, Selector};

pub async fn fetch_news(
    client: &ScraperClient,
    ticker: Option<&str>,
    limit: usize,
) -> Result<Vec<NewsRaw>> {
    let url = match ticker {
        Some(t) => format!("https://investasi.kontan.co.id/tag/{}", t.to_lowercase()),
        None => "https://investasi.kontan.co.id/news/".to_string(),
    };
    let html = client.get(&url).await?;
    let doc = Html::parse_document(&html);
    let article_sel = Selector::parse("article.list-berita, div.list-berita, li")
        .map_err(|e| ScraperError::Failed(e.to_string()))?;
    let title_sel =
        Selector::parse("h2.title a, h1 a, a").map_err(|e| ScraperError::Failed(e.to_string()))?;
    let summary_sel =
        Selector::parse("p.lead, p").map_err(|e| ScraperError::Failed(e.to_string()))?;
    let mut out = Vec::new();
    for node in doc.select(&article_sel).take(limit) {
        if let Some(a) = node.select(&title_sel).next() {
            let title = a.text().collect::<Vec<_>>().join(" ").trim().to_string();
            let href = a.value().attr("href").unwrap_or("").to_string();
            if title.len() > 5 && href.starts_with("http") {
                let summary = node
                    .select(&summary_sel)
                    .next()
                    .map(|p| p.text().collect::<Vec<_>>().join(" ").trim().to_string());
                out.push(NewsRaw {
                    ticker: ticker.map(|s| s.to_uppercase()),
                    title,
                    summary,
                    url: href,
                    source: "kontan".to_string(),
                    published_at: None,
                });
            }
        }
    }
    Ok(out)
}
