import axios from "axios";

export const http = axios.create({ baseURL: "" });

export type AgentResult = {
  id: number;
  ticker?: string;
  analysis_date: string;
  signal: string;
  confidence?: number;
  tp1?: string;
  tp2?: string;
  stop_loss?: string;
  risk_reward?: string;
  technical_summary?: string;
  news_summary?: string;
  fundamental_summary?: string;
  final_narrative?: string;
  created_at?: string;
};

export type Stock = {
  ticker: string;
  name: string;
  sector?: string;
  subsector?: string;
  market_cap?: number;
};

export const api = {
  screener: {
    getResults: (params?: Record<string, unknown>) => http.get("/api/screener", { params }),
    getSignals: () => http.get("/api/screener/signals")
  },
  stocks: {
    getAll: () => http.get("/api/stocks"),
    getDetail: (ticker: string) => http.get("/api/stocks/" + ticker),
    getOhlcv: (ticker: string, days?: number) => http.get("/api/stocks/" + ticker + "/ohlcv", { params: { days } }),
    getIndicators: (ticker: string) => http.get("/api/stocks/" + ticker + "/indicators"),
    getAnalysis: (ticker: string) => http.get("/api/stocks/" + ticker + "/analysis"),
    getNews: (ticker: string) => http.get("/api/stocks/" + ticker + "/news"),
    getFundamental: (ticker: string) => http.get("/api/stocks/" + ticker + "/fundamental"),
    triggerAnalysis: (ticker: string) => http.post("/api/stocks/" + ticker + "/analyze")
  },
  auth: {
    login: (email: string, password: string) => http.post("/api/auth/login", { email, password }),
    register: (email: string, password: string) => http.post("/api/auth/register", { email, password }),
    logout: () => http.post("/api/auth/logout")
  },
  watchlist: {
    get: () => http.get("/api/watchlist"),
    add: (ticker: string) => http.post("/api/watchlist/" + ticker),
    remove: (ticker: string) => http.delete("/api/watchlist/" + ticker)
  }
};
