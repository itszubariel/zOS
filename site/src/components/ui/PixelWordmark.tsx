"use client";

import { useEffect, useRef } from "react";

const Z = ["00000", "00000", "11111", "00010", "00100", "01000", "11111"];
const O = ["01110", "10001", "10001", "10001", "10001", "10001", "01110"];
const S = ["01111", "10000", "10000", "01110", "00001", "00001", "11110"];

const rows = Array.from({ length: 7 }, (_, r) => `${Z[r]}0${O[r]}0${S[r]}`);
const COLS = rows[0].length;

export function PixelWordmark() {
  const root = useRef<HTMLDivElement>(null);
  const cells = useRef<HTMLSpanElement[]>([]);

  useEffect(() => {
    const el = root.current;
    if (!el) return;
    const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const list = cells.current.filter(Boolean);
    let raf = 0;
    let mx = -1e4;
    let my = -1e4;
    let t0 = performance.now();
    let visible = false;
    let inside = false;

    const io = new IntersectionObserver(
      ([en]) => {
        visible = en.isIntersecting;
        if (visible) {
          t0 = performance.now();
          if (!raf) raf = requestAnimationFrame(loop);
        }
      },
      { threshold: 0.05 },
    );
    io.observe(el);

    const loop = () => {
      raf = 0;
      if (!visible) return;
      const now = performance.now();
      const box = el.getBoundingClientRect();
      const cw = box.width / COLS;
      let busy = false;
      for (const c of list) {
        const col = +c.dataset.c!;
        const row = +c.dataset.r!;
        const on = c.dataset.on === "1";
        const cx = box.left + (col + 0.5) * cw;
        const cy = box.top + (row + 0.5) * cw;
        const d = Math.hypot(cx - mx, cy - my);
        const near = inside ? Math.max(0, 1 - d / (cw * 3.2)) : 0;
        const appear = reduce ? 1 : Math.min(1, Math.max(0, (now - t0 - (col * 40 + row * 25)) / 260));
        const o = on ? (0.5 + near * 0.5) * appear : (0.03 + near * 0.3) * appear;
        c.style.opacity = o.toFixed(3);
        c.style.transform = `scale(${appear.toFixed(3)})`;
        if (appear < 1) busy = true;
      }
      if (!reduce || busy || inside) raf = requestAnimationFrame(loop);
    };

    const move = (e: PointerEvent) => {
      mx = e.clientX;
      my = e.clientY;
      const box = el.getBoundingClientRect();
      inside = e.clientY > box.top - 80 && e.clientY < box.bottom + 80;
      if (!raf && visible) raf = requestAnimationFrame(loop);
    };
    window.addEventListener("pointermove", move, { passive: true });
    if (reduce && !raf) raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      io.disconnect();
      window.removeEventListener("pointermove", move);
    };
  }, []);

  let n = 0;
  return (
    <div
      ref={root}
      aria-hidden="true"
      className="mx-auto w-full select-none"
      style={{ display: "grid", gridTemplateColumns: `repeat(${COLS}, 1fr)`, gap: "clamp(3px, 0.6vw, 8px)", maxWidth: "min(100%, 1040px)" }}
    >
      {rows.flatMap((row, r) =>
        row.split("").map((ch, c) => {
          const i = n++;
          const on = ch === "1";
          return (
            <span
              key={i}
              ref={(node) => {
                if (node) cells.current[i] = node;
              }}
              data-r={r}
              data-c={c}
              data-on={on ? "1" : "0"}
              className="block aspect-square"
              style={{
                background: on ? "var(--c-accent)" : "var(--c-line-strong)",
                        opacity: 0,
                willChange: "transform, opacity",
              }}
            />
          );
        }),
      )}
    </div>
  );
}
