"use client";

import { useMemo, useState } from "react";
import { useParams } from "next/navigation";
import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api";
import { AgentAnalysis } from "@/components/AgentAnalysis";
import { CandlestickChart } from "@/components/CandlestickChart";

type NewsItem = {
  id: number;
  title: string;
  url: string;
  summary?: string;
  source?: string;
};

type Tab = "Overview" | "Chart" | "Analysis" | "News" | "Fundamental";

export default function StockPage() {
  const params = useParams<{ ticker: string }>();
  const ticker = params.ticker.toUpperCase();
  const [tab, setTab] = useState<Tab>("Overview");
  const detail = useQuery({ queryKey: ["stock", ticker], queryFn: async () => (await api.stocks.getDetail(ticker)).data.data });
  const ohlcv = useQuery({ queryKey: ["ohlcv", ticker], queryFn: async () => (await api.stocks.getOhlcv(ticker, 90)).data.data });
  const indicators = useQuery({ queryKey: ["indicators", ticker], queryFn: async () => (await api.stocks.getIndicators(ticker)).data.data });
  const analysis = useQuery({ queryKey: ["analysis", ticker], queryFn: async () => (await api.stocks.getAnalysis(ticker)).data.data });
  const news = useQuery({ queryKey: ["news", ticker], queryFn: async () => (await api.stocks.getNews(ticker)).data.data as NewsItem[] });
  const fundamental = useQuery({ queryKey: ["fundamental", ticker], queryFn: async () => (await api.stocks.getFundamental(ticker)).data.data });
  const latest = ohlcv.data?.[ohlcv.data.length - 1];
  const tabs: Tab[] = ["Overview", "Chart", "Analysis", "News", "Fundamental"];
  const fundamentalRows = useMemo(() => Object.entries(fundamental.data || {}).filter(([key]) => !["id", "ticker", "created_at"].includes(key)), [fundamental.data]);

  return (
    <div className="space-y-6 p-5">
      <header className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-2xl font-bold">{ticker}</h1>
          <p className="text-sm text-slate-600">{detail.data?.name || "Saham IDX"} / {detail.data?.sector || "Sector pending"}</p>
        </div>
        <div className="text-right">
          <div className="text-xs text-slate-500">Harga terakhir</div>
          <div className="text-2xl font-bold">Rp{latest?.close || "-"}</div>
        </div>
      </header>

      <div className="flex flex-wrap gap-2 border-b border-line">
        {tabs.map((item) => (
          <button
            key={item}
            onClick={() => setTab(item)}
            className={item === tab ? "border-b-2 border-emerald-700 px-3 py-2 text-sm font-bold text-emerald-800" : "px-3 py-2 text-sm text-slate-600"}
          >
            {item}
          </button>
        ))}
      </div>

      {tab === "Overview" && (
        <section className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-4">
            <Metric label="RSI" value={indicators.data?.rsi_14 || "-"} />
            <Metric label="MACD" value={indicators.data?.macd_histogram || "-"} />
            <Metric label="Volume Ratio" value={indicators.data?.volume_ratio || "-"} />
            <Metric label="Signal" value={analysis.data?.signal || "WAIT"} />
          </div>
          <AgentAnalysis result={analysis.data} />
        </section>
      )}

      {tab === "Chart" && <CandlestickChart data={ohlcv.data || []} />}
      {tab === "Analysis" && <AgentAnalysis result={analysis.data} />}

      {tab === "News" && (
        <section className="rounded-lg border border-line bg-[#fbfcf8] p-5">
          <h2 className="font-bold">News</h2>
          <div className="mt-4 grid gap-3">
            {(news.data || []).map((item) => (
              <a key={item.id} href={item.url} className="rounded-md border border-line bg-panel p-3 hover:border-emerald-500">
                <div className="text-sm font-semibold text-emerald-800">{item.title}</div>
                <p className="mt-1 text-sm text-slate-600">{item.summary || item.source || "Ringkasan belum tersedia"}</p>
              </a>
            ))}
          </div>
        </section>
      )}

      {tab === "Fundamental" && (
        <section className="rounded-lg border border-line bg-[#fbfcf8] p-5">
          <h2 className="font-bold">Fundamental</h2>
          <div className="mt-4 overflow-x-auto">
            <table className="w-full min-w-[520px] text-sm">
              <tbody>
                {fundamentalRows.map(([key, value]) => (
                  <tr key={key} className="border-t border-line">
                    <td className="px-3 py-2 font-medium capitalize">{key.replaceAll("_", " ")}</td>
                    <td className="px-3 py-2 text-right text-slate-700">{String(value ?? "-")}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </div>
  );
}

function Metric({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-line bg-[#fbfcf8] p-4">
      <div className="text-xs text-slate-500">{label}</div>
      <div className="mt-1 font-bold">{value}</div>
    </div>
  );
}
