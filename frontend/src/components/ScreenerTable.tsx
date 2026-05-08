"use client";

import Link from "next/link";
import { useMemo, useState } from "react";
import { ArrowUpDown, Play } from "lucide-react";
import { AgentResult, api } from "@/lib/api";
import { formatRp } from "@/lib/utils";
import { SignalBadge } from "./SignalBadge";

type Props = { rows: AgentResult[] };

export function ScreenerTable({ rows }: Props) {
  const [sort, setSort] = useState<keyof AgentResult>("confidence");
  const [signal, setSignal] = useState("ALL");
  const filtered = useMemo(() => {
    const data = rows.filter((r) => signal === "ALL" || r.signal === signal);
    return [...data].sort((a, b) => String(b[sort] ?? "").localeCompare(String(a[sort] ?? ""), "id-ID", { numeric: true }));
  }, [rows, signal, sort]);
  const signals = ["ALL", "STRONG_BUY", "BUY", "WAIT", "AVOID", "STRONG_AVOID"];
  return (
    <div className="overflow-hidden rounded-lg border border-line bg-[#fbfcf8]">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line p-3">
        <select value={signal} onChange={(e) => setSignal(e.target.value)} className="rounded-md border border-line bg-white px-3 py-2 text-sm">
          {signals.map((s) => <option key={s}>{s}</option>)}
        </select>
        <div className="text-sm text-slate-600">{filtered.length} hasil</div>
      </div>
      <div className="overflow-x-auto">
        <table className="w-full min-w-[820px] text-sm">
          <thead className="bg-panel text-left text-xs uppercase text-slate-500">
            <tr>
              {["ticker", "signal", "confidence", "tp1", "stop_loss"].map((col) => (
                <th key={col} className="px-4 py-3">
                  <button className="inline-flex items-center gap-1" onClick={() => setSort(col as keyof AgentResult)}>{col}<ArrowUpDown className="h-3 w-3" /></button>
                </th>
              ))}
              <th className="px-4 py-3">Narasi</th>
              <th className="px-4 py-3">Aksi</th>
            </tr>
          </thead>
          <tbody>
            {filtered.map((row) => (
              <tr key={row.id} className={row.signal === "STRONG_BUY" ? "bg-emerald-50" : row.signal === "STRONG_AVOID" ? "bg-rose-50" : "border-t border-line"}>
                <td className="px-4 py-3 font-semibold"><Link href={"/stock/" + row.ticker}>{row.ticker}</Link></td>
                <td className="px-4 py-3"><SignalBadge signal={row.signal} /></td>
                <td className="px-4 py-3">{row.confidence ?? 0}%</td>
                <td className="px-4 py-3">{formatRp(row.tp1)}</td>
                <td className="px-4 py-3">{formatRp(row.stop_loss)}</td>
                <td className="max-w-md px-4 py-3 text-slate-600">{row.final_narrative || "-"}</td>
                <td className="px-4 py-3">
                  <button onClick={() => row.ticker && api.stocks.triggerAnalysis(row.ticker)} className="inline-flex items-center gap-2 rounded-md bg-ink px-3 py-2 text-white">
                    <Play className="h-3.5 w-3.5" /> Analisis
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
