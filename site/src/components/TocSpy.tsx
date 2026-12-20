"use client";

import { useEffect, useState } from "react";

export function TocSpy({ items }: { items: { id: string; text: string }[] }) {
  const [active, setActive] = useState("");
  useEffect(() => {
    const els = items.map((h) => document.getElementById(h.id)).filter((e): e is HTMLElement => !!e);
    const io = new IntersectionObserver(
      (es) => {
        for (const e of es) if (e.isIntersecting) setActive(e.target.id);
      },
      { rootMargin: "-12% 0px -78% 0px" },
    );
    els.forEach((e) => io.observe(e));
    return () => io.disconnect();
  }, [items]);
  return (
    <ul className="max-h-[70vh] space-y-1 overflow-y-auto border-l border-line pr-2">
      {items.map((h) => (
        <li key={h.id}>
          <a
            href={`#${h.id}`}
            className={`-ml-px block border-l-2 py-1 pl-3 text-[13px] leading-snug transition-all duration-300 ${active === h.id ? "border-accent pl-4 text-fg" : "border-transparent text-muted hover:text-fg"}`}
          >
            {h.text}
          </a>
        </li>
      ))}
    </ul>
  );
}
