"use client";

import { useEffect, useRef } from "react";
import { hash, readPalette, watchTheme, whileActive } from "@/components/home/heroUtil";

const GLYPHS: Record<string, string[]> = {
  z: ["00000", "00000", "11111", "00010", "00100", "01000", "11111"],
  O: ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
  S: ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
};

const COLS = 17;
const ROWS = 7;

type P = { tx: number; ty: number; x: number; y: number; vx: number; vy: number; d: number; kind: number; hot: number };

function targets() {
  const out: { x: number; y: number }[] = [];
  let ox = 0;
  for (const ch of "zOS") {
    GLYPHS[ch].forEach((row, y) =>
      [...row].forEach((v, x) => {
        if (v === "1") out.push({ x: ox + x, y });
      }),
    );
    ox += 6;
  }
  return out;
}

const TARGETS = targets();

export function PixelWord({ className = "max-w-[600px]" }: { className?: string }) {
  const box = useRef<HTMLDivElement>(null);
  const cv = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const el = box.current!;
    const c = cv.current!;
    const g = c.getContext("2d")!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const fine = window.matchMedia("(pointer: fine)").matches;
    let pal = readPalette();
    let W = 0;
    let H = 0;
    let cell = 0;
    let dpr = 1;
    let parts: P[] = [];
    let mx = -9999;
    let my = -9999;
    let t0 = 0;
    let raf = 0;
    let prev = 0;

    const build = () => {
      parts = TARGETS.map((t, i) => ({
        tx: t.x,
        ty: t.y,
        x: (hash(i * 3) * 2 - 0.5) * COLS,
        y: -ROWS * (0.6 + hash(i * 5 + 1) * 2.2),
        vx: 0,
        vy: 0,
        d: 0.55 + hash(i * 7 + 2) * 0.9 + t.x * 0.035,
        kind: hash(i * 11 + 3) < 0.2 ? 1 : hash(i * 13 + 4) < 0.12 ? 2 : 0,
        hot: 0,
      }));
      t0 = performance.now();
    };

    const size = () => {
      const r = el.getBoundingClientRect();
      W = r.width;
      H = r.height;
      cell = W / COLS;
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      c.width = Math.floor(W * dpr);
      c.height = Math.floor(H * dpr);
      if (reduce) {
        parts.forEach((p) => {
          p.x = p.tx;
          p.y = p.ty;
        });
        render(1e9);
      }
    };

    const render = (now: number) => {
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.clearRect(0, 0, W, H);
      const sweep = reduce ? -10 : ((now - t0) / 1000 / 4.5) % 1;
      const sx = sweep * (COLS + 8) - 4;
      const s = Math.floor(cell * 0.86);
      const off = Math.max(2, Math.round(cell * 0.14));
      g.globalAlpha = 0.22;
      g.fillStyle = pal.accent;
      for (const p of parts) g.fillRect(Math.round(p.x * cell) + off, Math.round(p.y * cell) + off, s, s);
      g.globalAlpha = 1;
      for (const p of parts) {
        const lit = Math.abs(p.tx - sx) < 1.2 || p.hot > 0.3;
        g.fillStyle = lit ? pal.accent : p.kind === 1 ? pal.pink : p.kind === 2 ? pal.cyan : pal.fg;
        g.fillRect(Math.round(p.x * cell), Math.round(p.y * cell), s, s);
      }
    };

    const start = () => {
      prev = performance.now();
      const frame = (now: number) => {
        raf = requestAnimationFrame(frame);
        const dt = Math.min(3, (now - prev) / 16.67);
        prev = now;
        const el0 = (now - t0) / 1000;
        const r = el.getBoundingClientRect();
        const px = (mx - r.left) / cell;
        const py = (my - r.top) / cell;
        for (const p of parts) {
          if (el0 < p.d) continue;
          let ax = (p.tx - p.x) * 0.075;
          let ay = (p.ty - p.y) * 0.075;
          const dx = p.x - px;
          const dy = p.y - py;
          const d = Math.hypot(dx, dy);
          p.hot *= 0.9;
          if (d < 3.6 && d > 0.01) {
            const k = (1 - d / 3.6) ** 2;
            ax += (dx / d) * k * 0.6;
            ay += (dy / d) * k * 0.6;
            p.hot = 1;
          }
          p.vx = (p.vx + ax * dt) * Math.pow(0.8, dt);
          p.vy = (p.vy + ay * dt) * Math.pow(0.8, dt);
          p.x += p.vx * dt;
          p.y += p.vy * dt;
        }
        render(now);
      };
      raf = requestAnimationFrame(frame);
      return () => cancelAnimationFrame(raf);
    };

    const move = (e: PointerEvent) => {
      mx = e.clientX;
      my = e.clientY;
    };

    build();
    size();
    const ro = new ResizeObserver(size);
    ro.observe(el);
    const unTheme = watchTheme(() => {
      pal = readPalette();
      if (reduce) render(1e9);
    });
    let unActive = () => {};
    if (!reduce) {
      unActive = whileActive(el, start);
      if (fine) window.addEventListener("pointermove", move);
    }
    return () => {
      unActive();
      ro.disconnect();
      unTheme();
      window.removeEventListener("pointermove", move);
    };
  }, []);

  return (
    <div ref={box} className={`relative w-full ${className}`} style={{ aspectRatio: `${COLS} / ${ROWS}` }} role="img" aria-label="zOS">
      <canvas ref={cv} className="absolute inset-0 size-full" />
    </div>
  );
}
