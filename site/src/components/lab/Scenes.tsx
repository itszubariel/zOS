"use client";

import Image from "next/image";
import { useEffect, useRef, useState } from "react";
import { Button } from "../Button";
import { CopyButton } from "../CopyButton";
import { Screens, shots } from "../Screens";
import { Window } from "../Window";
import { CoreLanes } from "./CoreLanes";
import { Paging } from "./Paging";
import { Pinned, seg } from "./Pinned";
import { Syscall } from "./Syscall";

export function RingsScene() {
  return (
    <Pinned id="rings" vh={380} tone="pink" eyebrow="0x0000_7fff_ffff_e000 / protection" title="Ring 3 asks. Ring 0 decides.">
      {(p) => <Syscall p={p} />}
    </Pinned>
  );
}

export function PagingScene() {
  return (
    <Pinned id="paging" vh={460} tone="cyan" eyebrow="0x0000_7fff_ffff_ffff / memory" title="Walk a virtual address through the page tables.">
      {(p) => <Paging p={p} />}
    </Pinned>
  );
}

export function CoresScene() {
  return (
    <Pinned id="cores" vh={340} tone="amber" eyebrow="0xffff_8000_0000_0000 / cores" title="More cores, less waiting.">
      {(p) => <CoreLanes p={p} />}
    </Pinned>
  );
}

export function ScreensScene() {
  return (
    <Pinned id="screens" vh={520} tone="cyan" eyebrow="0xffff_8000_00a0_0000 / desktop" title="Windows, panel, launcher, browser.">
      {(p, reduced) => {
        if (reduced) return <Screens />;
        const n = shots.length;
        const i = Math.min(n - 1, Math.floor(p * n));
        const local = p * n - i;
        const s = shots[i];
        return (
          <div className="grid h-full grid-rows-[auto_minmax(0,1fr)] gap-3">
            <div className="flex gap-5 self-start overflow-hidden">
              {shots.map((x, k) => (
                <div key={x.id} className={`flex shrink-0 items-baseline gap-2 whitespace-nowrap border-l-2 py-1 pl-3 font-mono transition-all duration-300 ${k === i ? "border-accent text-fg" : "border-line text-muted"}`}>
                  <span className={`text-[11px] ${k === i ? "text-accent" : ""}`}>{String(k + 1).padStart(2, "0")}</span>
                  <span className={`${k === i ? "text-[14px] lg:text-[15px]" : "text-[12px] lg:text-[13px]"} transition-all`}>{x.label}</span>
                </div>
              ))}
              
            </div>
            <div className="flex min-h-0 flex-col">
              <div className="min-h-0 flex-1" style={{ perspective: "1400px" }}>
                <div key={s.id} className="shot-in mx-auto h-full max-w-[min(100%,calc((100svh-25rem)*1.78))]" style={{ transform: `rotateY(${(local - 0.5) * -5}deg) rotateX(${(local - 0.5) * 2}deg) scale(${0.97 + Math.sin(local * Math.PI) * 0.03})`, transition: "transform .15s linear" }}>
                  <Window title={s.title}>
                    <Image src={`/screens/${s.id}-hd.png`} alt={s.alt} width={1920} height={1080} sizes="(min-width: 1152px) 880px, 100vw" className="block h-auto w-full" priority={i === 0} />
                  </Window>
                </div>
              </div>
              <p key={s.id} className="rise mt-3 max-w-2xl text-[14px] leading-relaxed text-muted md:text-[15px]">{s.text}</p>
            </div>
          </div>
        );
      }}
    </Pinned>
  );
}

const LINES = ["git clone https://github.com/itszubariel/ZOS", "cd ZOS", "./build.sh all"];

export function RunScene() {
  return (
    <Pinned id="try" vh={300} eyebrow="run it" title="Boot the real one in a few minutes.">
      {(p) => {
        const typed = seg(p, 0.04, 0.55) * LINES.reduce((a, l) => a + l.length + 4, 0);
        const starts = LINES.map((_, k) => LINES.slice(0, k).reduce((a, l) => a + l.length + 4, 0));
        const panel = seg(p, 0.6, 0.8);
        const boot = seg(p, 0.82, 1);
        return (
          <div className="grid h-full content-center gap-5 lg:grid-cols-[1.2fr_1fr]">
            <div className="overflow-hidden rounded-md border border-line bg-surface">
              <div className="flex items-center justify-between border-b border-line px-4 py-2.5">
                <p className="font-mono text-[12px] text-muted">shell</p>
                <CopyButton text={"git clone https://github.com/itszubariel/ZOS\ncd ZOS\n./build.sh all"} />
              </div>
              <pre className="min-h-[11rem] overflow-x-auto p-5 font-mono text-[13px] leading-[1.9] md:text-[13.5px]">
                <code>
                  {LINES.map((l, k) => {
                    const b = Math.max(0, typed - starts[k]);
                    if (b <= 0) return null;
                    const shown = l.slice(0, Math.floor(b));
                    const active = b < l.length + 2 && p < 0.55;
                    return (
                      <div key={k} className="whitespace-pre">
                        <span className="text-muted">$ </span>
                        {shown}
                        {active && <span className="caret-blink" />}
                      </div>
                    );
                  })}
                  {boot > 0 && (
                    <div className="mt-2 text-accent">
                      {"# QEMU opens a window, GRUB hands over, the kernel logs scroll past"}
                      <br />
                      {boot > 0.5 && "# then the desktop appears"}
                    </div>
                  )}
                </code>
              </pre>
            </div>
            <div className="rounded-md border border-line bg-surface p-6" style={{ opacity: panel, transform: `translateY(${(1 - panel) * 40}px)` }}>
              <h3 className="font-mono text-[15px] font-semibold">Then, in the terminal</h3>
              <p className="mt-2 text-[15px] leading-relaxed text-muted">
                Open it with <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">Ctrl+Alt+T</code> and type{" "}
                <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">help</code>. Try{" "}
                <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">pkg list</code> or{" "}
                <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">smptest</code>.
              </p>
              <p className="mt-3 text-[14px] text-muted">You need Rust, NASM, QEMU, GRUB and xorriso. The guide lists the packages for Arch and Debian.</p>
              <div className="mt-5 flex flex-wrap gap-3">
                <Button href="/docs/guide" variant="secondary">
                  Full guide
                </Button>
                <Button href="/download" variant="ghost">
                  Prebuilt ISO
                </Button>
              </div>
            </div>
          </div>
        );
      }}
    </Pinned>
  );
}

export function HistoryScene({ items }: { items: { version: string; tagline: string }[] }) {
  const view = useRef<HTMLDivElement>(null);
  const track = useRef<HTMLDivElement>(null);
  const [dist, setDist] = useState(0);
  useEffect(() => {
    const measure = () => {
      if (view.current && track.current) setDist(Math.max(0, track.current.scrollWidth - view.current.clientWidth));
    };
    const ro = new ResizeObserver(measure);
    if (view.current) ro.observe(view.current);
    if (track.current) ro.observe(track.current);
    return () => ro.disconnect();
  }, []);
  return (
    <Pinned id="history" vh={420} tone="amber" eyebrow="history" title="Built in the open, one release at a time.">
      {(p, reduced) => {
        const k = items.length;
        const e = seg(p, 0.04, 0.96);
        const active = Math.min(k - 1, Math.round(e * (k - 1)));
        return (
          <div className="flex h-full flex-col justify-center gap-6">
            <div className="relative select-none font-mono text-[22vw] font-semibold leading-none tracking-tighter text-line md:text-[170px]" aria-hidden="true">
              <span key={active} className="rise block text-transparent" style={{ WebkitTextStroke: "2px var(--c-accent)" }}>
                {items[active].version}
              </span>
            </div>
            <div ref={view} className={reduced ? "overflow-x-auto" : "overflow-hidden"}>
              <div ref={track} className="flex w-max gap-3" style={{ transform: reduced ? undefined : `translateX(${-e * dist}px)` }}>
                {items.map((r, i) => (
                  <div key={r.version} className={`w-[min(72vw,280px)] shrink-0 rounded-md border p-4 transition-all duration-300 ${i === active ? "-translate-y-2 border-accent bg-raised" : "border-line bg-surface"}`}>
                    <p className={`font-mono text-[13px] ${i === active ? "text-accent" : "text-muted"}`}>v{r.version}</p>
                    <p className={`mt-2 text-[14px] leading-snug ${i === active ? "text-fg" : "text-muted"}`}>{r.tagline}</p>
                  </div>
                ))}
              </div>
            </div>
            <div>
              <Button href="/docs/changelog" variant="secondary" size="sm">
                Full changelog
              </Button>
            </div>
          </div>
        );
      }}
    </Pinned>
  );
}

export function HonestScene({ works, notYet }: { works: string[]; notYet: string[] }) {
  return (
    <Pinned id="honest" vh={380} tone="cyan" eyebrow="honest" title="What works, and what does not yet.">
      {(p) => {
        const e = seg(p, 0.04, 0.82);
        const kw = Math.floor(e * (works.length + 1));
        const kn = Math.floor(e * (notYet.length + 1));
        const col = (title: string, list: string[], k: number, tone: string, cls: string) => (
          <div className="glow-card flex flex-col p-3 md:p-5" style={{ ["--tone" as string]: tone }}>
            <div className="mb-2 flex items-baseline justify-between font-mono text-label font-medium md:mb-4">
              <span className={cls}>{title}</span>
              <span className="text-muted tabular-nums">
                {Math.min(k, list.length)}/{list.length}
              </span>
            </div>
            <ul className="space-y-1.5 text-[12.5px] leading-snug md:space-y-2.5 md:text-[15px]">
              {list.map((w, i) => (
                <li key={w} className="flex gap-3 transition-all duration-500" style={{ opacity: i < k ? 1 : 0, transform: i < k ? "none" : "translateX(-22px)" }}>
                  <span className={`mt-[0.4rem] size-1.5 shrink-0 rounded-full ${tone.includes("ok") ? "bg-ok" : "bg-amber"}`} aria-hidden="true" />
                  {w}
                </li>
              ))}
            </ul>
          </div>
        );
        return (
          <div className="flex h-full flex-col justify-center gap-3 md:gap-4">
            <p className="hidden max-w-xl text-[15px] text-muted md:block md:text-lg">zOS is one person&apos;s project. This is where it really stands.</p>
            <div className="grid gap-4 md:grid-cols-2">
              {col("Works today", works, kw, "var(--c-ok)", "text-ok")}
              {col("Not yet", notYet, kn, "var(--c-amber)", "text-amber")}
            </div>
            <p className="font-mono text-[12px] text-muted transition-opacity duration-500" style={{ opacity: p > 0.9 ? 1 : 0 }}>
              psst: type &quot;panic&quot; anywhere on this page.
            </p>
          </div>
        );
      }}
    </Pinned>
  );
}
