"use client";

import { useEffect, useRef } from "react";

const HALF = BigInt("0x7fffffffffff");
const KERNEL = BigInt("0xffff800000000000");

function addrAt(p: number) {
  const q = Math.min(0.9999, Math.max(0, p));
  if (q < 0.5) return BigInt(Math.floor(q * 2 * 1e6)) * HALF / BigInt(1e6);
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

  useEffect(() => {
    let raf = 0;
    const update = () => {
      raf = 0;
      const h = document.documentElement.scrollHeight - window.innerHeight;
      const p = h > 0 ? window.scrollY / h : 0;
      if (mark.current) mark.current.style.top = `${p * 100}%`;
      if (label.current) label.current.textContent = fmt(addrAt(p));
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
    };
  }, []);

  return (
    <div className="pointer-events-none fixed bottom-24 left-4 top-24 z-40 hidden w-40 2xl:block" aria-hidden="true">
      <div className="absolute inset-y-0 left-1.5 w-px bg-line" />
      <div className="absolute left-0 top-0 h-1/2 w-3 border-l border-t border-line-strong" />
      <div className="absolute bottom-0 left-0 h-[48%] w-3 border-b border-l border-line-strong" />
      <p className="absolute -left-1 top-[22%] -rotate-90 origin-left font-mono text-[10px] text-muted">user</p>
      <p className="absolute -left-1 top-[88%] -rotate-90 origin-left font-mono text-[10px] text-muted">kernel</p>
      <div ref={mark} className="absolute left-0 w-full" style={{ top: 0 }}>
        <div className="-mt-1 flex items-center gap-2">
          <span className="size-3 rounded-full bg-accent ring-4 ring-accent/20" />
          <div className="font-mono text-[10px] leading-tight">
            <span ref={label} className="block text-fg" />
            <span ref={zone} className="block text-muted" />
          </div>
        </div>
      </div>
    </div>
  );
}
