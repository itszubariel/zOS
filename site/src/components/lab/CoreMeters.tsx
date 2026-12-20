"use client";

import { useEffect, useState } from "react";

export function CoreMeters() {
  const [load, setLoad] = useState([0.2, 0.2, 0.2, 0.2]);
  const [ticks, setTicks] = useState(0);
  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const id = window.setInterval(() => {
      setTicks((t) => t + 1);
      setLoad((l) => l.map((v, i) => Math.min(1, Math.max(0.06, v + (Math.random() - 0.5) * (i === 0 ? 0.18 : 0.5)))));
    }, 320);
    return () => window.clearInterval(id);
  }, []);
  return (
    <div className="font-mono text-[12px]" aria-hidden="true">
      <div className="mb-2 flex items-center justify-between text-muted">
        <span>cpu</span>
        <span className="tabular-nums">tick {String(ticks).padStart(5, "0")} - illustrative</span>
      </div>
      <div className="space-y-1.5">
        {load.map((v, i) => (
          <div key={i} className="flex items-center gap-3">
            <span className="w-9 text-muted">cpu{i}</span>
            <div className="h-2 flex-1 overflow-hidden bg-raised">
              <div className="h-full bg-accent transition-[width] duration-300 ease-out" style={{ width: `${(v * 100).toFixed(0)}%` }} />
            </div>
            <span className="w-9 text-right tabular-nums text-fg">{(v * 100).toFixed(0)}%</span>
          </div>
        ))}
      </div>
    </div>
  );
}
