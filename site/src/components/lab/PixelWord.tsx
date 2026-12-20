"use client";

import { useEffect, useRef } from "react";

const GLYPHS: Record<string, string[]> = {
  z: ["00000", "00000", "11111", "00010", "00100", "01000", "11111"],
  O: ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
  S: ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
};

type Cell = { x: number; y: number; d: number; live: boolean; b: number };

function build(): Cell[] {
  const out: Cell[] = [];
  let ox = 0;
  let n = 0;
  for (const ch of "zOS") {
    GLYPHS[ch].forEach((row, y) =>
      [...row].forEach((v, x) => {
        if (v === "1") {
          const h = ((n * 2654435761) >>> 0) % 1000;
          out.push({ x: ox + x, y, d: 0.25 + (h / 1000) * 1.1 + (ox + x) * 0.012, live: h % 5 === 0, b: ((h * 7) % 100) / 100 });
          n++;
        }
      }),
    );
    ox += 6;
  }
  return out;
}

const CELLS = build();
const COLS = 17;
const ROWS = 7;

export function PixelWord({ className = "max-w-[640px]" }: { className?: string }) {
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = box.current!;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches || !window.matchMedia("(pointer: fine)").matches) return;
    const nodes = [...el.querySelectorAll<HTMLElement>(".px-cell")];
    let centers: { x: number; y: number }[] = [];
    let mx = -9999;
    let my = -9999;
    let raf = 0;
    const measure = () => {
      const r = el.getBoundingClientRect();
      const cell = r.width / COLS;
      centers = CELLS.map((c) => ({ x: r.left + (c.x + 0.5) * cell, y: r.top + (c.y + 0.5) * cell }));
    };
    const settle = window.setTimeout(measure, 2200);
    const frame = () => {
      raf = 0;
      const r = el.getBoundingClientRect();
      const cell = r.width / COLS;
      let moving = false;
      nodes.forEach((n, i) => {
        const c = centers[i];
        if (!c) return;
        const dx = c.x - mx;
        const dy = c.y - my;
        const d = Math.hypot(dx, dy);
        const reach = cell * 4.5;
        let tx = 0;
        let ty = 0;
        let sc = 1;
        if (d < reach && d > 0) {
          const k = (1 - d / reach) ** 2;
          tx = (dx / d) * k * cell * 2.2;
          ty = (dy / d) * k * cell * 2.2;
          sc = 1 - k * 0.45;
          moving = true;
        }
        n.style.animation = "none";
        n.style.transform = `translate3d(${tx.toFixed(1)}px, ${ty.toFixed(1)}px, 0) scale(${sc.toFixed(2)})`;
        n.style.background = tx || ty ? "var(--c-accent)" : "";
        n.style.opacity = "1";
      });
      if (moving) raf = requestAnimationFrame(frame);
    };
    const move = (e: PointerEvent) => {
      mx = e.clientX;
      my = e.clientY;
      if (!centers.length) measure();
      if (!raf) raf = requestAnimationFrame(frame);
    };
    const leave = () => {
      mx = my = -9999;
      if (!raf) raf = requestAnimationFrame(frame);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, { passive: true });
    el.addEventListener("pointerleave", leave);
    return () => {
      window.clearTimeout(settle);
      cancelAnimationFrame(raf);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure);
      el.removeEventListener("pointerleave", leave);
    };
  }, []);

  return (
    <div ref={box} className={`relative w-full ${className}`} style={{ aspectRatio: `${COLS} / ${ROWS}` }} role="img" aria-label="zOS">
      {CELLS.map((c, i) => (
        <span
          key={i}
          className={`px-cell ${c.live ? "px-live" : ""}`}
          style={{
            left: `${(c.x / COLS) * 100}%`,
            top: `${(c.y / ROWS) * 100}%`,
            width: `${(1 / COLS) * 100 - 0.9}%`,
            height: `${(1 / ROWS) * 100 - 1.5}%`,
            animationDelay: c.live ? `${c.d}s, ${(c.b * 6).toFixed(2)}s` : `${c.d}s`,
          }}
        />
      ))}
    </div>
  );
}
