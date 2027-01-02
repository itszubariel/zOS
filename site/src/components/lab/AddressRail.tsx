"use client";

import { useEffect, useRef } from "react";

const HALF = BigInt("0x7fffffffffff");
const KERNEL = BigInt("0xffff800000000000");

function addrAt(p: number) {
  const q = Math.min(0.9999, Math.max(0, p));
  if (q < 0.5) return (BigInt(Math.floor(q * 2 * 1e6)) * HALF) / BigInt(1e6);
  return KERNEL + (BigInt(Math.floor((q - 0.5) * 2 * 1e6)) * HALF) / BigInt(1e6);
}

function fmt(a: bigint) {
  const h = a.toString(16).padStart(16, "0");
  return `0x${h.slice(0, 4)}_${h.slice(4, 8)}_${h.slice(8, 12)}_${h.slice(12)}`;
}

export function AddressRail() {
  const mark = useRef<HTMLDivElement>(null);
  const label = useRef<HTMLSpanElement>(null);
  const zone = useRef<HTMLSpanElement>(null);
  const compact = useRef<HTMLSpanElement>(null);

  useEffect(() => {
    let raf = 0;
    const update = () => {
      raf = 0;
      const h = document.documentElement.scrollHeight - window.innerHeight;
      const p = h > 0 ? Math.min(1, Math.max(0, window.scrollY / h)) : 0;
      if (mark.current) mark.current.style.transform = `translateY(${p * (mark.current.parentElement?.clientHeight ?? 0)}px)`;
      if (label.current) label.current.textContent = fmt(addrAt(p));
      if (compact.current) compact.current.textContent = fmt(addrAt(p)).slice(0, 6);
      if (zone.current) zone.current.textContent = p < 0.5 ? "user space" : "kernel space";
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", on, { passive: true });
    window.addEventListener("resize", on);
    return () => {
      window.removeEventListener("scroll", on);
      window.removeEventListener("resize", on);
      if (raf) cancelAnimationFrame(raf);
    };
  }, []);

  return (
    <div className="pointer-events-none fixed bottom-24 left-2 top-24 z-40 hidden w-44 min-[1280px]:block" aria-hidden="true">
      <div
        className="absolute inset-y-0 left-[5px] w-[2px]"
        style={{ backgroundImage: "repeating-linear-gradient(180deg, var(--c-line-strong) 0 4px, transparent 4px 10px)" }}
      />
      <div className="absolute left-0 top-0 h-1/2 w-3 border-l-2 border-t-2 border-line-strong" />
      <div className="absolute bottom-0 left-0 h-[48%] w-3 border-b-2 border-l-2 border-line-strong" />
      <p className="absolute -left-1 top-[22%] origin-left -rotate-90 font-mono text-[11px] text-muted">user</p>
      <p className="absolute -left-1 top-[88%] origin-left -rotate-90 font-mono text-[11px] text-muted">kernel</p>
      <div ref={mark} className="absolute left-0 top-0 w-full will-change-transform">
        <div className="-mt-1.5 flex items-center gap-2.5">
          <span className="size-3 shrink-0 bg-accent shadow-[3px_3px_0_0_var(--c-shadow)]" />
          <span ref={compact} className="hexline font-mono text-[10px] text-fg [writing-mode:vertical-rl] min-[1600px]:hidden" />
          <div className="hexline hidden font-mono text-[11px] leading-tight min-[1600px]:block">
            <span ref={label} className="block text-fg" />
            <span ref={zone} className="block text-muted" />
          </div>
        </div>
      </div>
    </div>
  );
}
