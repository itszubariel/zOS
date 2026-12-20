"use client";

import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "@/lib/hooks";

const GLYPHS = "01abcdef#$%&*<>[]{}/\\|=+-_";

export function Scramble({ text, className = "" }: { text: string; className?: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const reduced = useReducedMotion();
  const [shown, setShown] = useState<string | null>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el || reduced) return;
    let raf = 0;
    let started = false;
    const run = () => {
      started = true;
      const t0 = performance.now();
      const dur = 700 + text.length * 22;
      const tick = (now: number) => {
        const p = Math.min(1, (now - t0) / dur);
        const lock = Math.floor(p * text.length);
        let out = "";
        for (let i = 0; i < text.length; i++) {
          const c = text[i];
          out += i < lock || c === " " ? c : GLYPHS[(Math.random() * GLYPHS.length) | 0];
        }
        setShown(p >= 1 ? text : out);
        if (p < 1) raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
    };
    setShown(text.replace(/[^ ]/g, "\u00a0"));
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting && !started) {
          io.disconnect();
          run();
        }
      },
      { threshold: 0.4 },
    );
    io.observe(el);
    return () => {
      io.disconnect();
      cancelAnimationFrame(raf);
    };
  }, [text, reduced]);

  return (
    <span ref={ref} className={className} aria-label={text}>
      <span aria-hidden="true">{shown ?? text}</span>
    </span>
  );
}
