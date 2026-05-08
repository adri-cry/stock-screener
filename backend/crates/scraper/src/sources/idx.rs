use crate::{client::Result, client::ScraperClient, Announcement, FinancialData, StockInfo};
use serde_json::Value;

pub async fn fetch_stock_list(client: &ScraperClient) -> Result<Vec<StockInfo>> {
    let url = "https://www.idx.co.id/primary/StockData/GetStockSummary";
    let body = client.get(url).await?;
    let json: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    let array = json
        .as_array()
        .cloned()
        .or_else(|| json.get("data").and_then(|v| v.as_array()).cloned())
        .unwrap_or_default();
    Ok(array
        .into_iter()
        .filter_map(|v| {
            let ticker = v
                .get("Code")
                .or_else(|| v.get("kodeEmiten"))
                .or_else(|| v.get("Ticker"))
                .and_then(|x| x.as_str())?;
            let name = v
                .get("Name")
                .or_else(|| v.get("NamaEmiten"))
                .or_else(|| v.get("CompanyName"))
                .and_then(|x| x.as_str())
                .unwrap_or(ticker);
            Some(StockInfo {
                ticker: ticker.to_string(),
                name: name.to_string(),
                sector: None,
                subsector: None,
                market_cap: None,
            })
        })
        .collect())
}

pub async fn fetch_announcements(
    client: &ScraperClient,
    ticker: &str,
) -> Result<Vec<Announcement>> {
    let url = format!(
        "https://www.idx.co.id/primary/News/GetAnnouncement?emitenCode={}",
        ticker.to_uppercase()
    );
    let body = client.get(&url).await?;
    let json: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    let array = json
        .as_array()
        .cloned()
        .or_else(|| json.get("data").and_then(|v| v.as_array()).cloned())
        .unwrap_or_default();
    Ok(array
        .into_iter()
        .filter_map(|v| {
            let title = v
                .get("Title")
                .or_else(|| v.get("Judul"))
                .and_then(|x| x.as_str())?
                .to_string();
            let url = v
                .get("Url")
                .or_else(|| v.get("Link"))
                .and_then(|x| x.as_str())
                .unwrap_or("https://www.idx.co.id")
                .to_string();
            Some(Announcement {
                ticker: ticker.to_uppercase(),
                title,
                url,
                published_at: None,
            })
        })
        .collect())
}

pub async fn fetch_financial_report(
    client: &ScraperClient,
    ticker: &str,
    period: &str,
) -> Result<FinancialData> {
    let url = format!(
        "https://www.idx.co.id/primary/ListedCompany/GetFinancialReport?KodeEmiten={}&Period={}",
        ticker.to_uppercase(),
        period
    );
    let body = client.get(&url).await.unwrap_or_default();
    let digits = |label: &str| -> Option<i64> {
        body.find(label).and_then(|idx| {
            let text = &body[idx..body.len().min(idx + 220)];
            text.chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<i64>()
                .ok()
        })
    };
    Ok(FinancialData {
        ticker: ticker.to_uppercase(),
        period: period.to_string(),
        revenue: digits("Revenue").or_else(|| digits("Penjualan")),
        net_income: digits("Net Income").or_else(|| digits("Laba")),
        total_assets: digits("Total Assets").or_else(|| digits("Aset")),
        total_equity: digits("Equity").or_else(|| digits("Ekuitas")),
        total_debt: digits("Debt").or_else(|| digits("Liabilitas")),
    })
}
