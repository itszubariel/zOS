"use client";

import { useEffect, useRef } from "react";

type P = { x: number; y: number; t: number; s: number };

export function PixelTrail() {
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const c = ref.current;
    if (!c) return;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches || !matchMedia("(hover: hover) and (pointer: fine)").matches) return;
    const ctx = c.getContext("2d");
    if (!ctx) return;
    const cell = 10;
    const life = 650;
    let dpr = 1;
    let w = 0;
    let h = 0;
    const pts: P[] = [];
    let last = "";
    let raf = 0;
    let running = false;
    let color = "207,227,255";

    const resize = () => {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = window.innerWidth;
      h = window.innerHeight;
      c.width = w * dpr;
      c.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const readColor = () => {
      const v = getComputedStyle(document.documentElement).getPropertyValue("--c-accent").trim();
      const m = /^#([0-9a-f]{6})$/i.exec(v);
      if (m) {
        const n = parseInt(m[1], 16);
        color = `${(n >> 16) & 255},${(n >> 8) & 255},${n & 255}`;
      }
    };

    const frame = () => {
      const now = performance.now();
      ctx.clearRect(0, 0, w, h);
      for (let i = pts.length - 1; i >= 0; i--) {
        const p = pts[i];
        const a = 1 - (now - p.t) / life;
        if (a <= 0) {
          pts.splice(i, 1);
          continue;
        }
        const s = Math.max(2, Math.round(cell * p.s * (0.4 + a * 0.6)));
        ctx.fillStyle = `rgba(${color},${(a * 0.35).toFixed(3)})`;
        ctx.fillRect(p.x + (cell - s) / 2, p.y + (cell - s) / 2, s, s);
      }
      if (pts.length) raf = requestAnimationFrame(frame);
      else running = false;
    };

    const onMove = (e: PointerEvent) => {
      if (e.pointerType !== "mouse") return;
      const gx = Math.floor(e.clientX / cell) * cell;
      const gy = Math.floor(e.clientY / cell) * cell;
      const k = `${gx},${gy}`;
      if (k === last) return;
      last = k;
      pts.push({ x: gx, y: gy, t: performance.now(), s: 0.6 + Math.random() * 0.4 });
      if (pts.length > 90) pts.shift();
      if (!running) {
        running = true;
        readColor();
        raf = requestAnimationFrame(frame);
      }
    };

    resize();
    window.addEventListener("resize", resize);
    window.addEventListener("pointermove", onMove, { passive: true });
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", resize);
      window.removeEventListener("pointermove", onMove);
    };
  }, []);

  return <canvas ref={ref} aria-hidden="true" className="pointer-events-none fixed inset-0 z-[90] h-full w-full" />;
}
