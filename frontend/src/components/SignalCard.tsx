"use client";

import { AgentResult } from "@/lib/api";
import { formatRp } from "@/lib/utils";
import { SignalBadge } from "./SignalBadge";

export function SignalCard({ result }: { result: AgentResult }) {
  return (
    <article className="rounded-lg border border-line bg-[#fbfcf8] p-4">
      <div className="flex items-start justify-between gap-3">
        <div>
          <div className="text-lg font-bold">{result.ticker}</div>
          <div className="mt-1 text-xs text-slate-500">{result.analysis_date}</div>
        </div>
        <SignalBadge signal={result.signal} />
      </div>
      <div className="mt-4 grid grid-cols-3 gap-2 text-sm">
        <div>
          <div className="text-xs text-slate-500">TP1</div>
          <div className="font-semibold">{formatRp(result.tp1)}</div>
        </div>
        <div>
          <div className="text-xs text-slate-500">SL</div>
          <div className="font-semibold">{formatRp(result.stop_loss)}</div>
        </div>
        <div>
          <div className="text-xs text-slate-500">Conf</div>
          <div className="font-semibold">{result.confidence ?? 0}%</div>
        </div>
      </div>
      <p className="mt-4 line-clamp-3 text-sm text-slate-700">{result.final_narrative}</p>
    </article>
  );
}
