"use client";

import { useEffect, useState } from "react";
import { Logo } from "./Logo";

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
  const cells = 24;
  const filled = Math.min(cells, Math.round((shown / (lines.length + 1)) * cells));
  return (
    <div className={`boot grid place-items-center px-6 ${leaving ? "leaving" : ""}`} role="presentation" aria-hidden="true">
      <div className="w-full max-w-md font-mono text-[13px] leading-[1.9]">
        <div className="mb-6 flex items-center gap-3">
          <Logo size={32} />
          <span className="font-display text-[28px] font-extrabold tracking-[-0.04em]">zOS</span>
        </div>
        {lines.slice(0, shown).map(([tag, text], i) => (
          <div key={i} className="boot-line flex gap-3">
            <span className={`w-14 shrink-0 whitespace-nowrap ${tag ? "text-ok" : "text-muted"}`}>{tag ? "[ ok ]" : "      "}</span>
            <span className={tag ? "text-fg" : "text-muted"}>{text}</span>
          </div>
        ))}
        {shown > lines.length && <div className="mt-2 text-accent">zOS {version} - welcome.</div>}
        <div className="mt-6 flex gap-[3px]">
          {Array.from({ length: cells }, (_, i) => (
            <span key={i} className={`h-2 flex-1 ${i < filled ? "bg-accent" : "bg-line"}`} />
          ))}
        </div>
        <p className="mt-3 text-[12px] text-muted">Press any key to skip</p>
      </div>
    </div>
  );
}
