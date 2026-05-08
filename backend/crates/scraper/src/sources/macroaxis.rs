use crate::{client::Result, client::ScraperClient, FundamentalRaw};

fn extract_metric(html: &str, label: &str) -> Option<i64> {
    let idx = html.to_lowercase().find(&label.to_lowercase())?;
    let text = &html[idx..html.len().min(idx + 320)];
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse::<i64>().ok()
}

pub async fn fetch_fundamentals(client: &ScraperClient, ticker: &str) -> Result<FundamentalRaw> {
    let url = format!(
        "https://www.macroaxis.com/financial_statements/{}",
        ticker.to_uppercase()
    );
    let html = client.get(&url).await.unwrap_or_default();
    Ok(FundamentalRaw {
        ticker: ticker.to_uppercase(),
        revenue: extract_metric(&html, "revenue"),
        net_income: extract_metric(&html, "net income"),
        total_assets: extract_metric(&html, "total assets"),
        total_equity: extract_metric(&html, "total equity"),
        total_debt: extract_metric(&html, "total debt"),
        eps: None,
        bvps: None,
        roe: None,
        roa: None,
        net_margin: None,
    })
}
