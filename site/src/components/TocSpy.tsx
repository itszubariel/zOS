"use client";

import { useEffect, useState } from "react";

export function TocSpy({ items }: { items: { id: string; text: string; meta?: string }[] }) {
  const [active, setActive] = useState(items[0]?.id ?? "");
  useEffect(() => {
    const els = items.map((h) => document.getElementById(h.id)).filter((e): e is HTMLElement => !!e);
    const update = () => {
      let cur = els[0]?.id ?? "";
      for (const e of els) {
        if (e.getBoundingClientRect().top <= window.innerHeight * 0.22) cur = e.id;
      }
      setActive(cur);
    };
    update();
    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);
    return () => {
      window.removeEventListener("scroll", update);
      window.removeEventListener("resize", update);
    };
  }, [items]);
  return (
    <ul className="max-h-[70vh] space-y-px overflow-y-auto border-l border-line">
      {items.map((h) => (
        <li key={h.id}>
          <a
            href={`#${h.id}`}
            aria-current={active === h.id ? "true" : undefined}
            className={`-ml-px flex items-baseline justify-between gap-3 border-l-2 py-1.5 pl-3 pr-2 text-[13px] leading-snug transition-colors ${
              active === h.id ? "border-accent text-fg" : "border-transparent text-muted hover:text-fg"
            }`}
          >
            <span>{h.text}</span>
            {h.meta && <span className="shrink-0 font-mono text-[11px] text-muted">{h.meta}</span>}
          </a>
        </li>
      ))}
    </ul>
  );
}
