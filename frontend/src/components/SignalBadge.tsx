import { ArrowDown, ArrowRight, ArrowUp } from "lucide-react";
import { cn } from "@/lib/utils";

const styles: Record<string, string> = {
  STRONG_BUY: "bg-emerald-700 text-white",
  BUY: "bg-emerald-100 text-emerald-800 border border-emerald-300",
  WAIT: "bg-amber-100 text-amber-800 border border-amber-300",
  AVOID: "bg-rose-100 text-rose-800 border border-rose-300",
  STRONG_AVOID: "bg-rose-700 text-white"
};

export function SignalBadge({ signal }: { signal?: string | null }) {
  const value = signal || "WAIT";
  const icon = value.includes("BUY") ? <ArrowUp className="h-3.5 w-3.5" /> : value.includes("AVOID") ? <ArrowDown className="h-3.5 w-3.5" /> : <ArrowRight className="h-3.5 w-3.5" />;
  return <span className={cn("inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs font-semibold", styles[value] || styles.WAIT)}>{icon}{value}</span>;
}
