"use client";

import { useState } from "react";
import "../docs/pages.css";

export function CopyBtn({ text, label = "Copy", className = "" }: { text: string; label?: string; className?: string }) {
  const [done, setDone] = useState(false);
  return (
    <button
      type="button"
      className={`zx-copy ${className}`}
      data-done={done}
      aria-live="polite"
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(text);
        } catch {
          const t = document.createElement("textarea");
          t.value = text;
          document.body.appendChild(t);
          t.select();
          document.execCommand("copy");
          t.remove();
        }
        setDone(true);
        setTimeout(() => setDone(false), 1600);
      }}
    >
      {done ? "Copied" : label}
    </button>
  );
}

export function CopyLine({ text, prompt = "$", title, wrap = false }: { text: string; prompt?: string; title?: string; wrap?: boolean }) {
  return (
    <div className="zx-panel">
      {title && <p className="border-b border-line px-4 py-2 text-[13px] text-muted">{title}</p>}
      <div className="flex items-start gap-3 p-3 sm:p-4">
        <code className={`min-w-0 flex-1 font-mono text-[13px] leading-relaxed ${wrap ? "break-all" : "overflow-x-auto whitespace-nowrap"}`}>
          <span className="select-none text-accent">{prompt} </span>
          {text}
        </code>
        <CopyBtn text={text} />
      </div>
    </div>
  );
}
