"use client";

import { useQuery } from "@tanstack/react-query";
import { Activity, BellRing, LineChart, TrendingUp } from "lucide-react";
import { api, AgentResult } from "@/lib/api";
import { ScreenerTable } from "@/components/ScreenerTable";

export default function DashboardPage() {
  const { data } = useQuery({
    queryKey: ["screener"],
    queryFn: async () => (await api.screener.getResults({ limit: 20 })).data.data as AgentResult[],
    refetchInterval: 30000
  });
  const rows = data || [];
  const buy = rows.filter((r) => r.signal === "BUY" || r.signal === "STRONG_BUY").length;
  const cards = [
    ["Saham dipantau", rows.length, Activity],
    ["Sinyal BUY hari ini", buy, TrendingUp],
    ["Alert terkirim", rows.filter((r) => r.signal === "STRONG_BUY").length, BellRing],
    ["Top confidence", rows[0]?.confidence ? rows[0].confidence + "%" : "-", LineChart]
  ] as const;
  return (
    <div className="space-y-6 p-5">
      <div>
        <h1 className="text-2xl font-bold">IDX Scalping Screener</h1>
        <p className="mt-1 text-sm text-slate-600">Scanner berbasis rule engine, database PostgreSQL, dan analisis Ollama lokal.</p>
      </div>
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        {cards.map(([label, value, Icon]) => (
          <div key={label} className="rounded-lg border border-line bg-[#fbfcf8] p-4">
            <Icon className="h-5 w-5 text-emerald-700" />
            <div className="mt-3 text-sm text-slate-500">{label}</div>
            <div className="text-2xl font-bold">{value}</div>
          </div>
        ))}
      </div>
      <ScreenerTable rows={rows} />
    </div>
  );
}
