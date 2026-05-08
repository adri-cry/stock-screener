use db::models::{Fundamental, Indicator, NewsArticle, OhlcvDaily};

fn f(v: &Option<rust_decimal::Decimal>) -> String {
    v.map(|x| x.round_dp(2).to_string())
        .unwrap_or_else(|| "-".to_string())
}

pub fn build_technical_context(ohlcv: &[OhlcvDaily], indicators: &Indicator) -> String {
    let latest = ohlcv.last();
    let prev = ohlcv.iter().rev().nth(1);
    let change = match (latest, prev) {
        (Some(l), Some(p)) => {
            let l = l.close.to_string().parse::<f64>().unwrap_or(0.0);
            let p = p.close.to_string().parse::<f64>().unwrap_or(0.0);
            if p > 0.0 {
                format!("{:.2}%", (l - p) / p * 100.0)
            } else {
                "-".to_string()
            }
        }
        _ => "-".to_string(),
    };
    let mut out = String::new();
    if let Some(l) = latest {
        out.push_str(&format!(
            "Data teknikal {} per {}: harga terakhir Rp{} (perubahan {}).\n",
            l.ticker.clone().unwrap_or_default(),
            l.date,
            l.close,
            change
        ));
    }
    out.push_str(&format!(
        "RSI(14): {}. MACD line {}, signal {}, histogram {}.\n",
        f(&indicators.rsi_14),
        f(&indicators.macd_line),
        f(&indicators.macd_signal),
        f(&indicators.macd_histogram)
    ));
    out.push_str(&format!(
        "Bollinger upper {}, middle {}, lower {}, bandwidth {}%.\n",
        f(&indicators.bb_upper),
        f(&indicators.bb_middle),
        f(&indicators.bb_lower),
        f(&indicators.bb_bandwidth)
    ));
    out.push_str(&format!("MA5 {}, MA20 {}, MA50 {}, EMA12 {}, EMA26 {}. Volume ratio {}x. ATR {}. Stoch K {}, D {}.\n", f(&indicators.ma_5), f(&indicators.ma_20), f(&indicators.ma_50), f(&indicators.ema_12), f(&indicators.ema_26), f(&indicators.volume_ratio), f(&indicators.atr_14), f(&indicators.stoch_k), f(&indicators.stoch_d)));
    out.push_str("OHLCV 14 hari terakhir:\nTanggal | Open | High | Low | Close | Volume\n");
    for r in ohlcv.iter().rev().take(14).rev() {
        out.push_str(&format!(
            "{} | {} | {} | {} | {} | {}\n",
            r.date, r.open, r.high, r.low, r.close, r.volume
        ));
    }
    out
}

pub fn build_news_context(articles: &[NewsArticle], ticker: &str) -> String {
    if articles.is_empty() {
        return format!("Tidak ada berita spesifik terbaru untuk {}. Perlakukan sentimen sebagai netral dan sebutkan keterbatasan data.", ticker);
    }
    let mut out = format!("Berita terbaru untuk {}:\n", ticker);
    for a in articles {
        let text = format!("{} {}", a.title, a.summary.clone().unwrap_or_default()).to_lowercase();
        let label = if ["naik", "laba", "akuisisi", "kontrak", "dividen", "buyback"]
            .iter()
            .any(|k| text.contains(k))
        {
            "indikasi positif"
        } else if ["turun", "rugi", "gugatan", "suspensi", "utang", "fraud"]
            .iter()
            .any(|k| text.contains(k))
        {
            "indikasi negatif"
        } else {
            "indikasi netral"
        };
        out.push_str(&format!(
            "- [{}] {} - {}\n  Ringkasan: {}\n",
            label,
            a.title,
            a.url,
            a.summary.clone().unwrap_or_default()
        ));
    }
    out
}

pub fn build_fundamental_context(fundamental: &Option<Fundamental>, ticker: &str) -> String {
    match fundamental {
        Some(fu) => format!(
            "Fundamental {} periode {}. Revenue {:?}, net income {:?}, assets {:?}, equity {:?}, debt {:?}. EPS {}, BVPS {}, ROE {}, ROA {}, DER {}, PBV {}, PER {}, net margin {}. Interpretasi dasar: ROE di atas 15% kuat, DER di atas 2 berisiko, PBV/PER tinggi dapat membatasi ruang scalping jika tidak didukung momentum.",
            ticker, fu.period, fu.revenue, fu.net_income, fu.total_assets, fu.total_equity, fu.total_debt, f(&fu.eps), f(&fu.bvps), f(&fu.roe), f(&fu.roa), f(&fu.der), f(&fu.pbv), f(&fu.per), f(&fu.net_margin)
        ),
        None => format!("Data fundamental terbaru untuk {} belum tersedia. Beri penilaian netral dan jelaskan bahwa keputusan scalping lebih bertumpu pada teknikal dan berita.", ticker),
    }
}
