"use client";

import { useState } from "react";

export function CopyButton({ text, label = "Copy" }: { text: string; label?: string }) {
  const [done, setDone] = useState(false);
  return (
    <button
      type="button"
      onClick={async () => {
        await navigator.clipboard.writeText(text);
        setDone(true);
        setTimeout(() => setDone(false), 1600);
      }}
      className="rounded-sm border border-line-strong px-2.5 py-1 font-mono text-[12px] text-muted transition-colors hover:bg-raised hover:text-fg"
      aria-live="polite"
    >
      {done ? "Copied" : label}
    </button>
  );
}
