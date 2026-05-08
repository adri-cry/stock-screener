use crate::models::Fundamental;
use sqlx::PgPool;

pub async fn upsert_fundamental(
    pool: &PgPool,
    f: &Fundamental,
) -> Result<Fundamental, sqlx::Error> {
    sqlx::query_as::<_, Fundamental>(
        "INSERT INTO fundamentals (ticker,period,period_type,revenue,net_income,total_assets,total_equity,total_debt,eps,bvps,roe,roa,der,pbv,per,dividend_yield,gross_margin,net_margin)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
         ON CONFLICT (ticker,period,period_type) DO UPDATE SET revenue=EXCLUDED.revenue, net_income=EXCLUDED.net_income, total_assets=EXCLUDED.total_assets,
         total_equity=EXCLUDED.total_equity, total_debt=EXCLUDED.total_debt, eps=EXCLUDED.eps, bvps=EXCLUDED.bvps, roe=EXCLUDED.roe,
         roa=EXCLUDED.roa, der=EXCLUDED.der, pbv=EXCLUDED.pbv, per=EXCLUDED.per, dividend_yield=EXCLUDED.dividend_yield,
         gross_margin=EXCLUDED.gross_margin, net_margin=EXCLUDED.net_margin
         RETURNING *"
    )
    .bind(&f.ticker).bind(&f.period).bind(&f.period_type).bind(f.revenue).bind(f.net_income).bind(f.total_assets)
    .bind(f.total_equity).bind(f.total_debt).bind(f.eps).bind(f.bvps).bind(f.roe).bind(f.roa).bind(f.der).bind(f.pbv)
    .bind(f.per).bind(f.dividend_yield).bind(f.gross_margin).bind(f.net_margin).fetch_one(pool).await
}

pub async fn get_latest_fundamental(
    pool: &PgPool,
    ticker: &str,
) -> Result<Option<Fundamental>, sqlx::Error> {
    sqlx::query_as::<_, Fundamental>(
        "SELECT * FROM fundamentals WHERE ticker=$1 ORDER BY period DESC, created_at DESC LIMIT 1",
    )
    .bind(ticker.to_uppercase())
    .fetch_optional(pool)
    .await
}
