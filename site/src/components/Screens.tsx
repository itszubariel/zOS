"use client";

import Image from "next/image";
import { useState } from "react";

export const shots = [
  { id: "desk", label: "Desktop", title: "zOS desktop", alt: "The zOS desktop with a terminal, the Notes app and the panel", text: "Windows you can drag, resize, maximize and switch with Alt+Tab, four workspaces, a panel with a task list, and a launcher." },
  { id: "browser", label: "Browser", title: "zOS start page - Browser", alt: "The zOS browser showing the zOS start page", text: "An experimental browser with HTML, links, images and a slice of CSS. This is zosrs.com/start, a page written for it." },
  { id: "term", label: "Terminal", title: "Terminal - /home/guest", alt: "The zOS terminal running zfetch, a user program and the multi-core benchmark", text: "A shell with file redirection and plenty of commands (type help), plus real programs running in user mode." },
  { id: "launch", label: "Launcher", title: "Launcher", alt: "The zOS launcher listing the apps", text: "Thirteen apps: browser, terminal, files, notes, viewer, player, calculator, monitor, settings, snake, paint and more." },
  { id: "settings", label: "Settings", title: "Settings", alt: "The zOS settings window showing the hardware summary", text: "Theme, hostname, display, memory, CPU cores, sound, storage and network, all detected at boot." },
];

export function ShotFrame({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="border border-line-strong bg-surface">
      <div className="flex items-center gap-3 border-b border-line-strong bg-raised px-3 py-2">
        <div className="flex gap-1" aria-hidden="true">
          <span className="size-2 bg-pink" />
          <span className="size-2 bg-amber" />
          <span className="size-2 bg-ok" />
        </div>
        <p className="truncate font-mono text-[12px] text-muted">{title}</p>
      </div>
      {children}
    </div>
  );
}

export function Screens() {
  const [active, setActive] = useState(0);
  const shot = shots[active];
  return (
    <div>
      <div role="tablist" aria-label="Screenshots" className="mb-6 flex flex-wrap gap-2">
        {shots.map((s, i) => (
          <button
            key={s.id}
            role="tab"
            aria-selected={i === active}
            onClick={() => setActive(i)}
            className={`h-9 border px-3.5 font-mono text-[13px] transition-colors ${
              i === active ? "border-accent bg-raised text-fg" : "border-line text-muted hover:-translate-y-0.5 hover:text-fg"
            }`}
          >
            {s.label}
          </button>
        ))}
      </div>
      <div className="[filter:drop-shadow(6px_6px_0_color-mix(in_srgb,var(--c-accent)_16%,transparent))]">
      <ShotFrame title={shot.title}>
        <div key={shot.id} className="shot-in">
        <Image
          src={`/screens/${shot.id}-hd.png`}
          alt={shot.alt}
          width={1920}
          height={1080}
          sizes="(min-width: 1152px) 1088px, 100vw"
          className="block h-auto w-full"
          priority={active === 0}
        />
        </div>
      </ShotFrame>
      </div>
      <p key={shot.id} className="rise mt-5 max-w-2xl text-muted">{shot.text}</p>
    </div>
  );
}
