"use client";

import { useEffect, useRef } from "react";

export function PixelField() {
  const wrap = useRef<HTMLDivElement>(null);
  const cv = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const box = wrap.current!;
    const c = cv.current!;
    const g = c.getContext("2d")!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const S = 18;
    let cols = 0;
    let rows = 0;
    let heat = new Float32Array(0);
    let accent = "#8f9bff";
    let line = "#262a36";
    let raf = 0;
    let visible = true;
    let mx = -1;
    let my = -1;
    let dpr = 1;
    let t = 0;

    const colors = () => {
      const cs = getComputedStyle(document.documentElement);
      accent = cs.getPropertyValue("--c-accent").trim() || accent;
      line = cs.getPropertyValue("--c-line-strong").trim() || line;
    };
    const size = () => {
      const r = box.getBoundingClientRect();
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      c.width = Math.floor(r.width * dpr);
      c.height = Math.floor(r.height * dpr);
      cols = Math.ceil(r.width / S);
      rows = Math.ceil(r.height / S);
      heat = new Float32Array(cols * rows);
    };
    const bump = (x: number, y: number, v: number) => {
      if (x < 0 || y < 0 || x >= cols || y >= rows) return;
      const i = y * cols + x;
      heat[i] = Math.min(1, heat[i] + v);
    };
    const move = (e: PointerEvent) => {
      const r = box.getBoundingClientRect();
      const x = Math.floor((e.clientX - r.left) / S);
      const y = Math.floor((e.clientY - r.top) / S);
      if (x === mx && y === my) return;
      mx = x;
      my = y;
      bump(x, y, 1);
      bump(x + 1, y, 0.5);
      bump(x - 1, y, 0.5);
      bump(x, y + 1, 0.5);
      bump(x, y - 1, 0.5);
    };
    const down = (e: PointerEvent) => {
      const r = box.getBoundingClientRect();
      const x = Math.floor((e.clientX - r.left) / S);
      const y = Math.floor((e.clientY - r.top) / S);
      for (let k = 0; k < 18; k++) {
        const a = (k / 18) * Math.PI * 2;
        for (let d = 1; d < 9; d++) bump(Math.round(x + Math.cos(a) * d), Math.round(y + Math.sin(a) * d), Math.max(0, 1 - d * 0.11));
      }
    };
    const frame = () => {
      raf = requestAnimationFrame(frame);
      if (!visible) return;
      t++;
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.clearRect(0, 0, c.width, c.height);
      if (!reduce && t % 3 === 0) {
        for (let k = 0; k < 3; k++) bump((Math.random() * cols) | 0, (Math.random() * rows) | 0, 0.45 + Math.random() * 0.4);
      }
      for (let y = 0; y < rows; y++) {
        for (let x = 0; x < cols; x++) {
          const i = y * cols + x;
          const h = heat[i];
          if (h > 0.02) {
            g.globalAlpha = Math.min(1, h);
            g.fillStyle = accent;
            const s = 4 + h * (S - 6);
            g.fillRect(x * S + (S - s) / 2, y * S + (S - s) / 2, s, s);
            heat[i] = h * 0.94;
          } else {
            g.globalAlpha = 0.55;
            g.fillStyle = line;
            g.fillRect(x * S + S / 2 - 1, y * S + S / 2 - 1, 2, 2);
          }
        }
      }
      g.globalAlpha = 1;
    };

    colors();
    size();
    const ro = new ResizeObserver(size);
    ro.observe(box);
    const io = new IntersectionObserver(([e]) => (visible = e.isIntersecting));
    io.observe(box);
    const mo = new MutationObserver(colors);
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerdown", down);
    raf = requestAnimationFrame(frame);
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      io.disconnect();
      mo.disconnect();
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerdown", down);
    };
  }, []);

  return (
    <div ref={wrap} className="pointer-events-none absolute inset-0 [mask-image:linear-gradient(to_bottom,black_55%,transparent)]" aria-hidden="true">
      <canvas ref={cv} className="size-full" />
    </div>
  );
}
