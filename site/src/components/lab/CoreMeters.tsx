"use client";

import { useEffect, useRef, useState } from "react";
import { whileActive } from "@/components/home/heroUtil";

const SEG = 12;
const TONES = ["bg-accent", "bg-pink", "bg-cyan", "bg-amber"];

export function CoreMeters() {
  const [load, setLoad] = useState([0.34, 0.22, 0.48, 0.15]);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    return whileActive(root.current!, () => {
      const id = window.setInterval(
        () => setLoad((l) => l.map((v, i) => Math.min(1, Math.max(0.06, v + (Math.random() - 0.5) * (i === 0 ? 0.2 : 0.55))))),
        340,
      );
      return () => window.clearInterval(id);
    });
  }, []);

  return (
    <div ref={root} className="font-mono text-[12px]" aria-hidden="true">
      <div className="mb-2 flex items-center justify-between text-muted">
        <span>cpu</span>
        <span>illustrative</span>
      </div>
      <div className="space-y-1.5">
        {load.map((v, i) => {
          const on = Math.round(v * SEG);
          return (
            <div key={i} className="flex items-center gap-2.5">
              <span className="w-9 text-muted">cpu{i}</span>
              <div className="flex flex-1 gap-[2px]">
                {Array.from({ length: SEG }, (_, s) => (
                  <span key={s} className={`h-2 flex-1 transition-colors duration-200 ${s < on ? TONES[i] : "bg-raised"}`} />
                ))}
              </div>
              <span className="w-9 text-right tabular-nums text-fg">{(v * 100).toFixed(0)}%</span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
