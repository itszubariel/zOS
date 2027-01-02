"use client";

import { useState } from "react";

export function CopyButton({ text, label = "Copy" }: { text: string; label?: string }) {
  const [done, setDone] = useState(false);
  return (
    <span className="pix-focus pix inline-flex bg-line-strong p-px">
      <button
        type="button"
        onClick={async () => {
          await navigator.clipboard.writeText(text);
          setDone(true);
          setTimeout(() => setDone(false), 1600);
        }}
        className={`pix bg-canvas px-3 py-1 font-mono text-[12px] transition-colors hover:bg-raised hover:text-fg active:translate-y-px ${done ? "text-ok" : "text-muted"}`}
        aria-live="polite"
      >
        {done ? "Copied" : label}
      </button>
    </span>
  );
}
