"use client";

import { createChart, ColorType, type CandlestickData, type HistogramData } from "lightweight-charts";
import { useEffect, useRef } from "react";

type Ohlcv = { date: string; open: string; high: string; low: string; close: string; volume: number };

export function CandlestickChart({ data }: { data: Ohlcv[] }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!ref.current) return;
    const chart = createChart(ref.current, {
      height: 420,
      layout: { background: { type: ColorType.Solid, color: "#fbfcf8" }, textColor: "#17211b" },
      grid: { vertLines: { color: "#e2e7dc" }, horzLines: { color: "#e2e7dc" } },
      rightPriceScale: { borderColor: "#d8ded2" },
      timeScale: { borderColor: "#d8ded2" }
    });
    const candles = chart.addCandlestickSeries({ upColor: "#047857", downColor: "#be123c", borderVisible: false, wickUpColor: "#047857", wickDownColor: "#be123c" });
    const candleData: CandlestickData[] = data.map((d) => ({ time: d.date, open: Number(d.open), high: Number(d.high), low: Number(d.low), close: Number(d.close) }));
    candles.setData(candleData);
    const volume = chart.addHistogramSeries({ priceFormat: { type: "volume" }, priceScaleId: "", color: "#9aa58f" });
    const volumeData: HistogramData[] = data.map((d) => ({ time: d.date, value: d.volume, color: Number(d.close) >= Number(d.open) ? "#86efac" : "#fecdd3" }));
    volume.setData(volumeData);
    chart.timeScale().fitContent();
    const resize = () => chart.applyOptions({ width: ref.current?.clientWidth || 800 });
    resize();
    window.addEventListener("resize", resize);
    return () => { window.removeEventListener("resize", resize); chart.remove(); };
  }, [data]);
  return <div ref={ref} className="h-[420px] w-full rounded-lg border border-line bg-[#fbfcf8]" />;
}
