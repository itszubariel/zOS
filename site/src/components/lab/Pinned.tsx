"use client";

import { useEffect, useRef, useState, type ReactNode } from "react";
import { useReducedMotion } from "@/lib/hooks";
import { Scramble } from "../Scramble";

const tones = { accent: "var(--c-accent)", pink: "var(--c-pink)", cyan: "var(--c-cyan)", amber: "var(--c-amber)" };

export function Pinned({
  id,
  vh,
  eyebrow,
  title,
  tone = "accent",
  children,
}: {
  id?: string;
  vh: number;
  eyebrow: string;
  title: string;
  tone?: keyof typeof tones;
  children: (p: number, reduced: boolean) => ReactNode;
}) {
  const ref = useRef<HTMLElement>(null);
  const [pRaw, setP] = useState(0);
  const reduced = useReducedMotion();
  const p = reduced ? 1 : pRaw;

  useEffect(() => {
    if (reduced) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const el = ref.current;
      if (!el) return;
      const span = el.offsetHeight - window.innerHeight + 64;
      setP(Math.min(1, Math.max(0, (64 - el.getBoundingClientRect().top) / span)));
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
  }, [reduced]);

  const color = tones[tone];
  return (
    <section ref={ref} id={id} className="relative border-t border-line" style={{ height: reduced ? "auto" : `${vh}vh` }}>
      <div className="pixrule absolute inset-x-0 top-0" aria-hidden="true" />
      <div className={reduced ? "py-16" : "sticky top-16 flex h-[calc(100svh-4rem)] flex-col overflow-hidden"}>
        <div className="mx-auto flex min-h-0 w-full max-w-6xl flex-1 flex-col px-5 pb-4 pt-6 sm:px-8 md:pt-8">
          <header className="mb-4 shrink-0 md:mb-6">
            <p className="eyebrow-bar mb-2 font-mono text-label font-medium" style={{ color }}>
              {eyebrow}
            </p>
            <h2 className="text-[24px] font-semibold leading-[1.1] tracking-[-0.02em] md:text-[36px]">
              <Scramble text={title} />
            </h2>
          </header>
          <div className="min-h-0 flex-1">{children(p, reduced)}</div>
          {!reduced && (
            <div className="mt-3 flex shrink-0 items-center gap-3 font-mono text-[10px] text-muted" aria-hidden="true">
              <span className="w-8 tabular-nums">{String(Math.round(p * 100)).padStart(3, "0")}%</span>
              <div className="h-[3px] flex-1 bg-line">
                <div className="h-full origin-left" style={{ background: color, transform: `scaleX(${p})` }} />
              </div>
              <span>scroll</span>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}

export const lerp = (a: number, b: number, t: number) => a + (b - a) * Math.min(1, Math.max(0, t));
export const seg = (p: number, a: number, b: number) => Math.min(1, Math.max(0, (p - a) / (b - a)));
