use crate::config::AppConfig;
use agent::{ollama::OllamaClient, AgentPipeline};
use db::queries::agent_results;
use screener_filter::run_screener;
use screener_scraper::{ScraperClient, ScrapingCoordinator};
use sqlx::PgPool;
use tokio::time::{interval, Duration};
use tracing::{error, info};

pub async fn start_scheduler(pool: PgPool, config: AppConfig) -> anyhow::Result<()> {
    let client = ScraperClient::new(config.rate_limit_delay_ms)?;
    let coordinator = ScrapingCoordinator::new(client, pool.clone(), config.max_concurrent_scrapes);
    let ohlcv_coord = coordinator.clone();
    let news_coord = coordinator.clone();
    let fund_coord = coordinator.clone();
    let pool_for_screener = pool.clone();
    let pipeline = AgentPipeline::new(
        OllamaClient::new(&config.ollama_base_url, &config.ollama_model),
        pool.clone(),
    );
    let telegram_cfg = config.clone();
    let pool_for_alerts = pool.clone();

    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(config.scrape_interval_minutes * 60));
        loop {
            tick.tick().await;
            if let Err(err) = ohlcv_coord.run_ohlcv_cycle().await {
                error!(error = %err, "ohlcv scheduler failed");
            }
        }
    });
    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(
            config.news_scrape_interval_minutes * 60,
        ));
        loop {
            tick.tick().await;
            if let Err(err) = news_coord.run_news_cycle().await {
                error!(error = %err, "news scheduler failed");
            }
        }
    });
    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(
            config.fundamental_sync_interval_hours * 3600,
        ));
        loop {
            tick.tick().await;
            if let Err(err) = fund_coord.run_fundamental_cycle().await {
                error!(error = %err, "fundamental scheduler failed");
            }
        }
    });
    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(300));
        loop {
            tick.tick().await;
            if let Err(err) = run_screener(&pool_for_screener).await {
                error!(error = %err, "screener failed");
            }
        }
    });
    tokio::spawn(async move {
        if let Err(err) = pipeline.run_queue_processor().await {
            error!(error = %err, "queue processor stopped");
        }
    });
    tokio::spawn(async move {
        let mut tick = interval(Duration::from_secs(120));
        loop {
            tick.tick().await;
            match agent_results::get_buy_signals_today(&pool_for_alerts).await {
                Ok(rows) => {
                    for row in rows.into_iter().filter(|r| r.signal == "STRONG_BUY") {
                        let _ = crate::telegram::send_signal_alert(
                            &telegram_cfg.telegram_bot_token,
                            &telegram_cfg.telegram_chat_id,
                            &row,
                        )
                        .await;
                    }
                }
                Err(err) => error!(error = %err, "alert polling failed"),
            }
        }
    });
    info!("scheduler started");
    Ok(())
}
