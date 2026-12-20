"use client";

import { useEffect, useState } from "react";
import { useInView, useReducedMotion } from "@/lib/hooks";

export function TypeLine({ lines, prompt = "$ ", className = "" }: { lines: string[]; prompt?: string; className?: string }) {
  const [ref, seen] = useInView<HTMLPreElement>(0.3);
  const reduced = useReducedMotion();
  const [n, setN] = useState(0);
  const total = lines.reduce((a, l) => a + l.length + 3, 0);

  useEffect(() => {
    if (!seen || reduced) return;
    const id = window.setInterval(() => {
      setN((c) => {
        if (c >= total) {
          window.clearInterval(id);
          return c;
        }
        return c + 1;
      });
    }, 22);
    return () => window.clearInterval(id);
  }, [seen, reduced, total]);

  const shown = reduced ? total : n;
  const starts = lines.map((_, i) => lines.slice(0, i).reduce((a, l) => a + l.length + 3, 0));
  return (
    <pre ref={ref} className={`overflow-x-auto p-5 font-mono text-[13px] leading-[1.9] ${className}`} style={{ minHeight: `${lines.length * 1.9 + 2.5}em` }}>
      <code>
        {lines.map((l, i) => {
          const b = shown - starts[i];
          if (b <= 0) return null;
          const typed = l.slice(0, b);
          const active = b < l.length + 2 && shown < total;
          return (
            <div key={i} className="whitespace-pre">
              <span className="text-accent">{prompt}</span>
              {typed}
              {active && <span className="caret-blink" />}
            </div>
          );
        })}
      </code>
    </pre>
  );
}
