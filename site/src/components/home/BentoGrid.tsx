"use client";

import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { site } from "@/lib/site";
import "./bottom.css";

function Cell({ className = "", title, text, children }: { className?: string; title: string; text: ReactNode; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [live, setLive] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const io = new IntersectionObserver(([e]) => setLive(e.isIntersecting), { threshold: 0.05 });
    io.observe(el);
    return () => io.disconnect();
  }, []);
  return (
    <div
      ref={ref}
      data-live={live ? "" : undefined}
      onPointerMove={(e) => {
        const r = e.currentTarget.getBoundingClientRect();
        e.currentTarget.style.setProperty("--mx", `${e.clientX - r.left}px`);
        e.currentTarget.style.setProperty("--my", `${e.clientY - r.top}px`);
      }}
      className={`hb-cell hb-panel hb-spot pix flex flex-col ${className}`}
    >
      <div className="flex min-h-[9rem] flex-1 items-center justify-center p-5 pb-2 md:p-6 md:pb-2">{children}</div>
      <div className="p-5 pt-3 md:p-6 md:pt-3">
        <h3 className="font-display text-[22px] font-bold leading-tight tracking-[-0.02em]">{title}</h3>
        <p className="mt-2 max-w-[52ch] text-[15px] leading-relaxed text-muted">{text}</p>
      </div>
    </div>
  );
}

function Kernel() {
  return (
    <div className="hb-mem w-full" aria-hidden="true">
      {Array.from({ length: 160 }, (_, i) => (
        <i key={i} style={{ animationDelay: `${((i * 37) % 29) * 0.15}s`, background: i % 11 === 0 ? "var(--c-pink)" : i % 7 === 0 ? "var(--c-cyan)" : undefined }} />
      ))}
    </div>
  );
}

const layers = ["DHCP, DNS", "IPv4, IPv6", "TCP", "TLS 1.3, 1.2"];

function Network() {
  return (
    <div className="relative w-full max-w-[300px]" aria-hidden="true">
      <div className="space-y-1.5" style={{ ["--drop" as string]: "150px" } as CSSProperties}>
        {layers.map((l, i) => (
          <div key={l} className="hb-layer border border-line px-3 py-1.5 font-mono text-[12px]" style={{ animationDelay: `${i * 0.5}s` }}>
            {l}
          </div>
        ))}
      </div>
      <span className="hb-packet absolute -left-4 top-1.5 block size-2.5 bg-pink" style={{ ["--drop" as string]: "134px" } as CSSProperties} />
      <span className="hb-packet absolute -right-4 top-1.5 block size-2.5 bg-accent" style={{ ["--drop" as string]: "134px", animationDelay: "-1.6s" } as CSSProperties} />
    </div>
  );
}

function Windows() {
  const win = (cls: string, pos: string, w: string, h: string, tint: string) => (
    <div className={`absolute border border-line-strong bg-surface ${cls} ${pos}`} style={{ width: w, height: h }}>
      <div className="flex h-3.5 items-center gap-1 border-b border-line bg-raised px-1.5">
        <span className="size-1.5 bg-line-strong" />
        <span className="size-1.5 bg-line-strong" />
      </div>
      <div className="space-y-1.5 p-2">
        <div className="h-1 w-2/3" style={{ background: tint }} />
        <div className="h-1 w-1/2 bg-line" />
        <div className="h-1 w-3/4 bg-line" />
      </div>
    </div>
  );
  return (
    <div className="relative h-[150px] w-full max-w-[300px]" aria-hidden="true">
      {win("hb-drift-a", "left-0 top-2", "58%", "96px", "var(--c-accent)")}
      {win("hb-drift-b", "left-[30%] top-8", "56%", "100px", "var(--c-cyan)")}
      {win("hb-drift-c", "left-[38%] top-[14px]", "50%", "84px", "var(--c-pink)")}
      <div className="absolute bottom-0 inset-x-0 flex h-4 items-center gap-1 border border-line bg-raised px-1.5">
        <span className="size-2 bg-accent" />
        <span className="h-1.5 w-8 bg-line-strong" />
        <span className="h-1.5 w-8 bg-line" />
      </div>
    </div>
  );
}

function Browser() {
  return (
    <div className="w-full max-w-[300px] border border-line-strong bg-canvas" aria-hidden="true">
      <div className="flex items-center gap-2 border-b border-line bg-raised px-2 py-1">
        <span className="size-1.5 bg-line-strong" />
        <span className="flex-1 truncate border border-line bg-surface px-1.5 font-mono text-[10px] text-muted">zosrs.com/start</span>
      </div>
      <div className="space-y-2 p-3">
        <div className="hb-line h-3 w-1/2 bg-fg" />
        <div className="hb-line h-1.5 w-full bg-line-strong" style={{ animationDelay: "0.2s" }} />
        <div className="hb-line h-1.5 w-5/6 bg-line-strong" style={{ animationDelay: "0.4s" }} />
        <div className="hb-line h-12 w-full bg-accent/25" style={{ animationDelay: "0.6s" }} />
        <div className="hb-line h-1.5 w-1/3 bg-accent" style={{ animationDelay: "0.8s" }} />
      </div>
    </div>
  );
}

function Packages() {
  const rows = ["mandel", "cheatsheet"];
  return (
    <div className="w-full max-w-[300px] space-y-2 font-mono text-[12px]" aria-hidden="true">
      <div className="text-muted">
        $ pkg install <span className="text-fg">mandel</span>
      </div>
      {rows.map((r, i) => (
        <div key={r} className="flex items-center justify-between border border-line px-3 py-2">
          <span>{r}</span>
          <span className="flex items-center gap-2 text-ok">
            sha256
            <span className="hb-tick grid size-4 place-items-center bg-ok text-canvas" style={{ animationDelay: `${i * 0.7}s` }}>
              <svg viewBox="0 0 8 8" className="size-3" fill="none" stroke="currentColor" strokeWidth="1.5" shapeRendering="crispEdges">
                <path d="M1 4l2 2 4-4" />
              </svg>
            </span>
          </span>
        </div>
      ))}
    </div>
  );
}

function Cores() {
  const colors = ["var(--c-accent)", "var(--c-cyan)", "var(--c-pink)", "var(--c-amber)"];
  return (
    <div className="w-full space-y-2" aria-hidden="true">
      {colors.map((c, i) => (
        <div key={c} className="flex items-center gap-3">
          <span className="w-9 font-mono text-[11px] text-muted">cpu{i}</span>
          <div className="h-5 flex-1 overflow-hidden bg-raised">
            <div className="hb-stripes h-full w-[calc(100%+64px)]" style={{ ["--hb-c" as string]: c, ["--hb-t" as string]: `${2.2 + i * 0.7}s`, opacity: 0.85 } as CSSProperties} />
          </div>
        </div>
      ))}
    </div>
  );
}

function Pipes() {
  const box = (t: string) => <span className="border border-line-strong bg-raised px-2.5 py-1.5 font-mono text-[12px]">{t}</span>;
  const pipe = (
    <span className="relative mx-1 block h-[2px] w-10 bg-line-strong sm:w-14" style={{ ["--run" as string]: "56px" } as CSSProperties}>
      <span className="hb-flow absolute -top-[3px] left-0 block size-2 bg-accent" />
    </span>
  );
  return (
    <div className="w-full" aria-hidden="true">
      <div className="flex items-center justify-center">
        {box("yes")}
        {pipe}
        {box("head -n 3")}
        {pipe}
        {box("tty")}
      </div>
      <div className="mt-4 flex flex-wrap justify-center gap-2 font-mono text-[11px] text-muted">
        {["ring 3", "NX", "SMEP", "SMAP"].map((t) => (
          <span key={t} className="border border-line px-2 py-0.5">
            {t}
          </span>
        ))}
      </div>
    </div>
  );
}

export function BentoGrid() {
  const k = (site.stats.rustLines / 1000).toFixed(1);
  return (
    <div className="grid gap-4 lg:grid-cols-12 lg:gap-5">
      <Cell
        className="lg:col-span-7 lg:row-span-2"
        title="A kernel with no libc and no std"
        text={`${site.stats.crates} crates and ${k}k lines of Rust: memory management, processes, signals, interrupts and the drivers, written for this and nothing else.`}
      >
        <Kernel />
      </Cell>
      <Cell className="lg:col-span-5" title="A network stack with TLS" text="DHCP, DNS, IPv4 and IPv6, and HTTPS over TLS 1.3 and 1.2 with verified certificates.">
        <Network />
      </Cell>
      <Cell className="lg:col-span-5" title="A window manager that draws everything" text="Drag, resize, maximize, Alt+Tab, four workspaces, a panel and a launcher, all in one framebuffer.">
        <Windows />
      </Cell>
      <Cell
        className="lg:col-span-5"
        title="Real user space"
        text="Programs run in ring 3 with page tables of their own. fork, exec, pipes and signals work, and NX, SMEP and SMAP are switched on."
      >
        <Pipes />
      </Cell>
      <Cell className="lg:col-span-7" title="Every core starts" text="All cores come up and can run parallel jobs. The desktop itself still runs on one.">
        <Cores />
      </Cell>
      <Cell className="lg:col-span-7" title="A tiny browser" text="HTML, links, images and a slice of CSS. No JavaScript, and only simple layouts.">
        <Browser />
      </Cell>
      <Cell className="lg:col-span-5" title="Packages with verified hashes" text="pkg downloads, checks the SHA-256 and installs. Everything comes from one server and one signing key.">
        <Packages />
      </Cell>
    </div>
  );
}
