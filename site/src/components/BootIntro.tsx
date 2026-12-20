"use client";

import { useEffect, useState } from "react";

const lines = [
  ["", "GRUB: loading zos.bin (Multiboot2)"],
  ["ok", "Starting kernel"],
  ["ok", "Memory manager ready (4 CPU cores)"],
  ["ok", "Display initialised"],
  ["ok", "Input devices online"],
  ["ok", "Sound card online"],
  ["ok", "Network adapter online"],
  ["ok", "Filesystem: restored"],
  ["ok", "Starting desktop"],
];

export function BootIntro({ version }: { version: string }) {
  const [shown, setShown] = useState(0);
  const [leaving, setLeaving] = useState(false);
  const [gone, setGone] = useState(false);

  useEffect(() => {
    if (document.documentElement.dataset.booted || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let i = 0;
    let t1 = 0;
    let t2 = 0;
    const finish = () => {
      window.clearInterval(id);
      window.clearTimeout(t1);
      try {
        sessionStorage.setItem("zos-booted", "1");
      } catch {}
      setLeaving(true);
      t2 = window.setTimeout(() => setGone(true), 650);
    };
    const id = window.setInterval(() => {
      i++;
      setShown(i);
      if (i >= lines.length + 1) {
        window.clearInterval(id);
        t1 = window.setTimeout(finish, 450);
      }
    }, 140);
    window.addEventListener("keydown", finish, { once: true });
    window.addEventListener("pointerdown", finish, { once: true });
    return () => {
      window.clearInterval(id);
      window.clearTimeout(t1);
      window.clearTimeout(t2);
      window.removeEventListener("keydown", finish);
      window.removeEventListener("pointerdown", finish);
    };
  }, []);

  if (gone) return null;
  const pct = Math.min(100, Math.round((shown / (lines.length + 1)) * 100));
  return (
    <div className={`boot grid place-items-center px-6 ${leaving ? "leaving" : ""}`} role="presentation" aria-hidden="true">
      <div className="w-full max-w-md font-mono text-[13px] leading-[1.9]">
        {lines.slice(0, shown).map(([tag, text], i) => (
          <div key={i} className="flex gap-3">
            <span className={`w-14 shrink-0 whitespace-nowrap ${tag ? "text-ok" : "text-muted"}`}>{tag ? "[ ok ]" : "      "}</span>
            <span className={tag ? "text-fg" : "text-muted"}>{text}</span>
          </div>
        ))}
        {shown > lines.length && <div className="mt-2 text-accent">zOS {version} - welcome.</div>}
        <div className="mt-6 h-[2px] w-full overflow-hidden bg-line">
          <div className="h-full bg-accent transition-[width] duration-150" style={{ width: `${pct}%` }} />
        </div>
        <p className="mt-3 text-[11px] text-muted">press any key to skip</p>
      </div>
    </div>
  );
}
