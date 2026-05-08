import { AgentResult } from "@/lib/api";
import { formatRp } from "@/lib/utils";
import { SignalBadge } from "./SignalBadge";

export function AgentAnalysis({ result }: { result?: AgentResult | null }) {
  if (!result) return <div className="rounded-lg border border-line bg-[#fbfcf8] p-5 text-sm text-slate-600">Belum ada analisis agent untuk ticker ini.</div>;
  return (
    <section className="rounded-lg border border-line bg-[#fbfcf8] p-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <SignalBadge signal={result.signal} />
        <div className="text-sm font-semibold">{result.confidence ?? 0}% confidence</div>
      </div>
      <div className="mt-5 grid gap-3 sm:grid-cols-3">
        <div className="rounded-md bg-panel p-3"><div className="text-xs text-slate-500">TP1</div><div className="font-bold">{formatRp(result.tp1)}</div></div>
        <div className="rounded-md bg-panel p-3"><div className="text-xs text-slate-500">TP2</div><div className="font-bold">{formatRp(result.tp2)}</div></div>
        <div className="rounded-md bg-panel p-3"><div className="text-xs text-slate-500">Stop Loss</div><div className="font-bold">{formatRp(result.stop_loss)}</div></div>
      </div>
      <div className="mt-5 grid gap-4 lg:grid-cols-3">
        <article><h3 className="text-sm font-bold">Technical</h3><p className="mt-2 text-sm text-slate-700">{result.technical_summary}</p></article>
        <article><h3 className="text-sm font-bold">News</h3><p className="mt-2 text-sm text-slate-700">{result.news_summary}</p></article>
        <article><h3 className="text-sm font-bold">Fundamental</h3><p className="mt-2 text-sm text-slate-700">{result.fundamental_summary}</p></article>
      </div>
      <p className="mt-5 border-t border-line pt-4 text-sm leading-6">{result.final_narrative}</p>
    </section>
  );
}
