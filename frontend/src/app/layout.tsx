import type { Metadata } from "next";
import { BarChart3, Bell, LayoutDashboard, ListChecks, Settings, Star } from "lucide-react";
import "./globals.css";
import { Providers } from "./providers";

export const metadata: Metadata = {
  title: "IDX Scalping Screener",
  description: "Rule-based IDX scalping screener dengan analisis Ollama lokal"
};

function marketStatus() {
  const now = new Date();
  const day = now.getDay();
  const hour = now.getHours();
  const minute = now.getMinutes();
  const current = hour * 60 + minute;
  const open = day >= 1 && day <= 5 && current >= 9 * 60 && current <= 15 * 60;
  return open ? "IDX Open" : "IDX Closed";
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  const menu = [
    ["Dashboard", LayoutDashboard],
    ["Screener", ListChecks],
    ["Watchlist", Star],
    ["Settings", Settings]
  ] as const;
  return (
    <html lang="id">
      <body>
        <Providers>
          <div className="min-h-screen lg:grid lg:grid-cols-[248px_1fr]">
            <aside className="border-r border-line bg-[#fbfcf8] px-5 py-5">
              <div className="flex items-center gap-3 font-bold">
                <BarChart3 className="h-6 w-6 text-emerald-700" />
                IDX Scalper
              </div>
              <nav className="mt-8 grid gap-1">
                {menu.map(([label, Icon]) => (
                  <button key={label} className="flex items-center gap-3 rounded-md px-3 py-2 text-left text-sm text-ink hover:bg-panel">
                    <Icon className="h-4 w-4" />
                    {label}
                  </button>
                ))}
              </nav>
            </aside>
            <main>
              <header className="sticky top-0 z-10 flex h-16 items-center justify-between border-b border-line bg-[#fbfcf8]/95 px-5">
                <div className="text-sm font-semibold">{marketStatus()}</div>
                <div className="flex items-center gap-3 text-sm text-slate-600">
                  <Bell className="h-4 w-4" />
                  Local Ollama
                </div>
              </header>
              {children}
            </main>
          </div>
        </Providers>
      </body>
    </html>
  );
}
