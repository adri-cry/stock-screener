CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE stocks (
    ticker VARCHAR(10) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    sector VARCHAR(100),
    subsector VARCHAR(100),
    market_cap BIGINT,
    listing_date DATE,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE ohlcv_daily (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    date DATE NOT NULL,
    open DECIMAL(12,2) NOT NULL,
    high DECIMAL(12,2) NOT NULL,
    low DECIMAL(12,2) NOT NULL,
    close DECIMAL(12,2) NOT NULL,
    volume BIGINT NOT NULL,
    value BIGINT,
    freq INTEGER,
    foreign_buy BIGINT,
    foreign_sell BIGINT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(ticker, date)
);

CREATE TABLE indicators (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    date DATE NOT NULL,
    rsi_14 DECIMAL(8,4),
    macd_line DECIMAL(12,6),
    macd_signal DECIMAL(12,6),
    macd_histogram DECIMAL(12,6),
    bb_upper DECIMAL(12,2),
    bb_middle DECIMAL(12,2),
    bb_lower DECIMAL(12,2),
    bb_bandwidth DECIMAL(8,4),
    ma_5 DECIMAL(12,2),
    ma_20 DECIMAL(12,2),
    ma_50 DECIMAL(12,2),
    ema_12 DECIMAL(12,2),
    ema_26 DECIMAL(12,2),
    volume_avg_5 BIGINT,
    volume_avg_20 BIGINT,
    volume_ratio DECIMAL(8,4),
    atr_14 DECIMAL(12,4),
    stoch_k DECIMAL(8,4),
    stoch_d DECIMAL(8,4),
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(ticker, date)
);

CREATE TABLE news_articles (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10),
    title TEXT NOT NULL,
    summary TEXT,
    url TEXT UNIQUE NOT NULL,
    source VARCHAR(100),
    published_at TIMESTAMPTZ,
    sentiment VARCHAR(20),
    sentiment_score DECIMAL(5,4),
    is_processed BOOLEAN DEFAULT false,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE fundamentals (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    period VARCHAR(10) NOT NULL,
    period_type VARCHAR(10),
    revenue BIGINT,
    net_income BIGINT,
    total_assets BIGINT,
    total_equity BIGINT,
    total_debt BIGINT,
    eps DECIMAL(12,4),
    bvps DECIMAL(12,4),
    roe DECIMAL(8,4),
    roa DECIMAL(8,4),
    der DECIMAL(8,4),
    pbv DECIMAL(8,4),
    per DECIMAL(8,4),
    dividend_yield DECIMAL(8,4),
    gross_margin DECIMAL(8,4),
    net_margin DECIMAL(8,4),
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(ticker, period, period_type)
);

CREATE TABLE screener_queue (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    score DECIMAL(8,4),
    triggered_rules JSONB,
    status VARCHAR(20) DEFAULT 'pending',
    queued_at TIMESTAMPTZ DEFAULT NOW(),
    processed_at TIMESTAMPTZ
);

CREATE TABLE agent_results (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    analysis_date DATE NOT NULL,
    signal VARCHAR(20) NOT NULL,
    confidence INTEGER,
    tp1 DECIMAL(12,2),
    tp2 DECIMAL(12,2),
    stop_loss DECIMAL(12,2),
    risk_reward DECIMAL(6,2),
    technical_summary TEXT,
    news_summary TEXT,
    fundamental_summary TEXT,
    final_narrative TEXT,
    raw_technical_json JSONB,
    raw_news_json JSONB,
    raw_fundamental_json JSONB,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE alerts_sent (
    id BIGSERIAL PRIMARY KEY,
    ticker VARCHAR(10),
    agent_result_id BIGINT REFERENCES agent_results(id),
    message TEXT,
    sent_at TIMESTAMPTZ DEFAULT NOW(),
    telegram_message_id BIGINT
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    plan VARCHAR(20) DEFAULT 'free',
    plan_expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id),
    token_hash VARCHAR(255) UNIQUE NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE watchlists (
    id BIGSERIAL PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    ticker VARCHAR(10) REFERENCES stocks(ticker),
    added_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(user_id, ticker)
);

CREATE INDEX idx_ohlcv_ticker_date ON ohlcv_daily(ticker, date DESC);
CREATE INDEX idx_indicators_ticker_date ON indicators(ticker, date DESC);
CREATE INDEX idx_news_ticker ON news_articles(ticker, published_at DESC);
CREATE INDEX idx_news_unprocessed ON news_articles(is_processed) WHERE is_processed = false;
CREATE INDEX idx_screener_queue_status ON screener_queue(status, queued_at);
CREATE INDEX idx_agent_results_ticker ON agent_results(ticker, analysis_date DESC);
