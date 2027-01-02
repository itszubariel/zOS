"use client";

import { useEffect, useRef } from "react";
import { hash, readPalette, watchTheme, whileActive } from "@/components/home/heroUtil";

const CAP = 3400;

export function PixelField() {
  const wrap = useRef<HTMLDivElement>(null);
  const cv = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const box = wrap.current!;
    const c = cv.current!;
    const g = c.getContext("2d")!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let pal = readPalette();
    let S = 20;
    let cols = 0;
    let rows = 0;
    let w = 0;
    let h = 0;
    let dpr = 1;
    let heat = new Float32Array(0);
    let delay = new Float32Array(0);
    let tone = new Uint8Array(0);
    let fired = new Uint8Array(0);
    let t0 = 0;
    let lastX = -1;
    let lastY = -1;
    let raf = 0;
    let prev = 0;

    const size = () => {
      const r = box.getBoundingClientRect();
      w = r.width;
      h = r.height;
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      c.width = Math.floor(w * dpr);
      c.height = Math.floor(h * dpr);
      S = w < 640 ? 26 : 20;
      while (Math.ceil(w / S) * Math.ceil(h / S) > CAP) S += 2;
      cols = Math.ceil(w / S);
      rows = Math.ceil(h / S);
      const n = cols * rows;
      heat = new Float32Array(n);
      delay = new Float32Array(n);
      tone = new Uint8Array(n);
      fired = new Uint8Array(n);
      const ax = cols * 0.72;
      const ay = rows * 0.42;
      const far = Math.hypot(Math.max(ax, cols - ax), Math.max(ay, rows - ay));
      for (let i = 0; i < n; i++) {
        const x = i % cols;
        const y = (i / cols) | 0;
        delay[i] = (Math.hypot(x - ax, (y - ay) * 1.3) / far) * 1500 + hash(i) * 260 + 350;
        const r2 = hash(i + 7777);
        tone[i] = r2 < 0.1 ? 1 : r2 < 0.17 ? 2 : 0;
      }
      t0 = performance.now();
      if (reduce) {
        for (let i = 0; i < n; i++) if (hash(i + 31) > 0.955) heat[i] = 0.35 + hash(i + 5) * 0.5;
        draw(0);
      }
    };

    const bump = (x: number, y: number, v: number) => {
      if (x < 0 || y < 0 || x >= cols || y >= rows) return;
      const i = y * cols + x;
      heat[i] = Math.min(1, heat[i] + v);
    };

    const paint = (cx: number, cy: number) => {
      bump(cx, cy, 1);
      bump(cx + 1, cy, 0.45);
      bump(cx - 1, cy, 0.45);
      bump(cx, cy + 1, 0.45);
      bump(cx, cy - 1, 0.45);
    };

    const move = (e: PointerEvent) => {
      if (reduce) return;
      const r = box.getBoundingClientRect();
      if (e.clientY < r.top || e.clientY > r.bottom) {
        lastX = -1;
        return;
      }
      const x = Math.floor((e.clientX - r.left) / S);
      const y = Math.floor((e.clientY - r.top) / S);
      if (x === lastX && y === lastY) return;
      if (lastX >= 0) {
        const steps = Math.max(Math.abs(x - lastX), Math.abs(y - lastY));
        for (let k = 1; k < steps; k++) paint(Math.round(lastX + ((x - lastX) * k) / steps), Math.round(lastY + ((y - lastY) * k) / steps));
      }
      paint(x, y);
      lastX = x;
      lastY = y;
    };

    const down = (e: PointerEvent) => {
      if (reduce) return;
      const r = box.getBoundingClientRect();
      if (e.clientY < r.top || e.clientY > r.bottom) return;
      const x = Math.floor((e.clientX - r.left) / S);
      const y = Math.floor((e.clientY - r.top) / S);
      for (let k = 0; k < 24; k++) {
        const a = (k / 24) * Math.PI * 2;
        for (let d = 1; d < 11; d++) bump(Math.round(x + Math.cos(a) * d), Math.round(y + Math.sin(a) * d), Math.max(0, 1.1 - d * 0.1));
      }
    };

    const colorOf = (i: number) => (tone[i] === 1 ? pal.pink : tone[i] === 2 ? pal.cyan : pal.accent);

    const draw = (now: number) => {
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.clearRect(0, 0, w, h);
      const el = now - t0;
      g.globalAlpha = 0.5;
      g.fillStyle = pal.lineStrong;
      g.beginPath();
      for (let y = 0; y < rows; y++) for (let x = 0; x < cols; x++) g.rect(x * S + S / 2 - 1, y * S + S / 2 - 1, 2, 2);
      g.fill();
      for (let i = 0; i < heat.length; i++) {
        if (!reduce && !fired[i] && el > delay[i]) {
          fired[i] = 1;
          heat[i] = Math.min(1, heat[i] + (tone[i] ? 1 : 0.85));
        }
        const v = heat[i];
        if (v < 0.03) continue;
        const x = i % cols;
        const y = (i / cols) | 0;
        const s = Math.max(2, Math.round((3 + v * (S - 7)) / 2) * 2);
        g.globalAlpha = Math.min(1, v * 1.1);
        g.fillStyle = colorOf(i);
        g.fillRect(x * S + (S - s) / 2, y * S + (S - s) / 2, s, s);
      }
      g.globalAlpha = 1;
    };

    const start = () => {
      prev = performance.now();
      const frame = (now: number) => {
        raf = requestAnimationFrame(frame);
        const dt = Math.min(3, (now - prev) / 16.67);
        prev = now;
        if (Math.random() < 0.12 * dt) bump((Math.random() * cols) | 0, (Math.random() * rows) | 0, 0.5 + Math.random() * 0.4);
        draw(now);
        const k = Math.pow(0.93, dt);
        for (let i = 0; i < heat.length; i++) heat[i] *= k;
      };
      raf = requestAnimationFrame(frame);
      return () => cancelAnimationFrame(raf);
    };

    size();
    const ro = new ResizeObserver(size);
    ro.observe(box);
    const unTheme = watchTheme(() => {
      pal = readPalette();
      if (reduce) draw(0);
    });
    let unActive = () => {};
    if (!reduce) {
      unActive = whileActive(box, start);
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerdown", down);
    }
    return () => {
      unActive();
      ro.disconnect();
      unTheme();
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerdown", down);
    };
  }, []);

  return (
    <div
      ref={wrap}
      className="pointer-events-none absolute inset-0 [mask-image:linear-gradient(to_bottom,black_60%,transparent)]"
      aria-hidden="true"
    >
      <canvas ref={cv} className="size-full" />
    </div>
  );
}
