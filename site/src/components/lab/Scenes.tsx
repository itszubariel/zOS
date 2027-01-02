"use client";

import Image from "next/image";
import { useEffect, useRef, useState } from "react";
import { Button } from "../Button";
import { CopyButton } from "../CopyButton";
import { Screens, ShotFrame, shots } from "../Screens";
import { useInView } from "@/lib/hooks";
import "../home/bottom.css";
import { CoreLanes } from "./CoreLanes";
import { Paging } from "./Paging";
import { Pinned, seg } from "./Pinned";
import { Syscall } from "./Syscall";

export function RingsScene() {
  return (
    <Pinned id="rings" vh={380} tone="pink" title="Ring 3 asks. Ring 0 decides.">
      {(p) => <Syscall p={p} />}
    </Pinned>
  );
}

export function PagingScene() {
  return (
    <Pinned id="paging" vh={460} tone="cyan" title="Walk a virtual address through the page tables.">
      {(p) => <Paging p={p} />}
    </Pinned>
  );
}

export function CoresScene() {
  return (
    <Pinned id="cores" vh={340} tone="amber" title="More cores, less waiting.">
      {(p) => <CoreLanes p={p} />}
    </Pinned>
  );
}

export function ScreensScene() {
  const box = useRef<HTMLDivElement>(null);
  const onMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    box.current?.style.setProperty("--px", String(((e.clientX - r.left) / r.width - 0.5) * 2));
    box.current?.style.setProperty("--py", String(((e.clientY - r.top) / r.height - 0.5) * 2));
  };
  return (
    <Pinned id="screens" vh={520} tone="cyan" title="Windows, panel, launcher, browser.">
      {(p, reduced) => {
        if (reduced) return <Screens />;
        const n = shots.length;
        const raw = Math.min(n - 1, p * n * 0.999);
        const fl = Math.floor(raw);
        const fr = seg(raw - fl, 0.3, 0.8);
        const pos = Math.min(n - 1, fl + fr * fr * (3 - 2 * fr));
        const i = Math.min(n - 1, Math.round(pos));
        const s = shots[i];
        return (
          <div className="grid h-full grid-rows-[minmax(0,1fr)_auto] gap-4 lg:grid-cols-[4fr_8fr] lg:grid-rows-1 lg:gap-10">
            <div className="relative order-1 min-h-0 lg:order-2 [container-type:size]" onPointerMove={onMove}>
              <div ref={box} className="absolute inset-0" style={{ perspective: "1700px", ["--px" as string]: 0, ["--py" as string]: 0 }}>
                <div className="absolute inset-0 transition-transform duration-200 ease-out [transform-style:preserve-3d]" style={{ transform: "rotateX(calc(4deg - var(--py) * 3deg)) rotateY(calc(-8deg + var(--px) * 5deg))" }}>
                  {shots.map((x, k) => {
                    const d = k - pos;
                    const t = Math.min(1, Math.max(0, -d));
                    const behind = Math.max(0, d);
                    const transform =
                      d <= 0
                        ? `translate(calc(-50% - ${t * 46}cqw), calc(-50% + ${t * 10}cqh)) translateZ(${t * 120}px) rotate(${-t * 9}deg)`
                        : `translate(calc(-50% + ${behind * 4.5}cqw), calc(-50% - ${behind * 6}cqh)) translateZ(${-behind * 70}px) scale(${1 - behind * 0.04})`;
                    const opacity = d <= 0 ? Math.max(0, 1 - t * 1.25) : Math.max(0, 1 - behind * 0.22);
                    return (
                      <div
                        key={x.id}
                        className="absolute left-1/2 top-1/2 [filter:drop-shadow(8px_8px_0_color-mix(in_srgb,var(--c-accent)_14%,transparent))]"
                        style={{ width: "min(86cqw, 150cqh)", transform, opacity, zIndex: n - k, transition: "transform .12s linear" }}
                      >
                        <ShotFrame title={x.title}>
                          <Image src={`/screens/${x.id}-hd.png`} alt={x.alt} width={1920} height={1080} sizes="(min-width: 1152px) 760px, 90vw" className="block h-auto w-full" priority={k === 0} />
                        </ShotFrame>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
            <div className="order-2 flex flex-col justify-center lg:order-1">
              <ol className="hidden gap-1 lg:grid">
                {shots.map((x, k) => (
                  <li key={x.id} className={`flex items-center gap-3 border-l-4 py-1.5 pl-3 font-display text-[22px] font-bold tracking-[-0.02em] transition-all duration-300 ${k === i ? "border-accent text-fg" : "border-line text-muted/60"}`}>
                    {x.label}
                  </li>
                ))}
              </ol>
              <p key={s.id} className="hb-rise text-[14px] leading-relaxed text-muted md:text-[15px] lg:mt-6">
                <span className="font-display text-[17px] font-bold text-fg lg:hidden">{s.label}. </span>
                {s.text}
              </p>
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
    <Pinned id="try" vh={300} title="Boot the real one in a few minutes.">
      {(p) => {
        const typed = seg(p, 0.04, 0.55) * LINES.reduce((a, l) => a + l.length + 4, 0);
        const starts = LINES.map((_, k) => LINES.slice(0, k).reduce((a, l) => a + l.length + 4, 0));
        const panel = seg(p, 0.6, 0.8);
        const boot = seg(p, 0.82, 1);
        return (
          <div className="grid h-full content-center gap-5 lg:grid-cols-[1.2fr_1fr]">
            <div className="pix border border-line bg-surface">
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
            <div className="pix border border-line bg-surface p-6" style={{ opacity: panel, transform: `translateY(${(1 - panel) * 40}px)` }}>
              <h3 className="font-display text-[24px] font-bold tracking-[-0.02em]">Then, in the terminal</h3>
              <p className="mt-2 text-[15px] leading-relaxed text-muted">
                Open it with <code className="border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">Ctrl+Alt+T</code> and type{" "}
                <code className="border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">help</code>. Try{" "}
                <code className="border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">pkg list</code> or{" "}
                <code className="border border-line bg-raised px-1.5 py-0.5 font-mono text-[13px] text-fg">smptest</code>.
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

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const niceDate = (d?: string) => {
  const m = d?.match(/^(\d{4})-(\d{2})-(\d{2})/);
  return m ? `${Number(m[3])} ${MONTHS[Number(m[2]) - 1]} ${m[1]}` : "";
};

export function HistoryScene({ items }: { items: { version: string; tagline: string; date?: string }[] }) {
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
    <Pinned id="history" vh={420} tone="amber" title="Built in the open, one release at a time.">
      {(p, reduced) => {
        const k = items.length;
        const e = seg(p, 0.04, 0.96);
        const active = Math.min(k - 1, Math.round(e * (k - 1)));
        return (
          <div className="flex h-full flex-col justify-center gap-5 md:gap-8">
            <div className="select-none font-display text-[26vw] font-extrabold leading-[0.85] tracking-[-0.05em] md:text-[190px]" aria-hidden="true">
              <span key={active} className="hb-rise block text-transparent" style={{ WebkitTextStroke: "2px var(--c-accent)" }}>
                {items[active].version}
              </span>
            </div>
            <div ref={view} className={reduced ? "overflow-x-auto pb-3" : "overflow-hidden"}>
              <div ref={track} className="relative flex w-max gap-4 pt-5" style={{ transform: reduced ? undefined : `translateX(${-e * dist}px)` }}>
                <span className="absolute inset-x-0 top-[9px] h-[2px] bg-line-strong" aria-hidden="true" />
                {items.map((r, i) => (
                  <div key={r.version} className="relative w-[min(72vw,270px)] shrink-0">
                    <span className={`absolute -top-5 left-0 block size-[18px] border-2 transition-all duration-300 ${i === active ? "border-accent bg-accent" : i < active ? "border-line-strong bg-line-strong" : "border-line-strong bg-canvas"}`} aria-hidden="true" />
                    <div className={`pix mt-3 border p-4 transition-all duration-300 ${i === active ? "-translate-y-1 border-accent bg-raised" : "border-line bg-surface"}`}>
                      <p className={`font-mono text-[14px] ${i === active ? "text-accent" : "text-muted"}`}>v{r.version}</p>
                      {r.date && <p className="font-mono text-[12px] text-muted">{niceDate(r.date)}</p>}
                      <p className={`mt-2 text-[14px] leading-snug ${i === active ? "text-fg" : "text-muted"}`}>{r.tagline}</p>
                    </div>
                  </div>
                ))}
              </div>
            </div>
            <div>
              <Button href="/docs/changelog" variant="secondary" size="sm">
                Read the full changelog
              </Button>
            </div>
          </div>
        );
      }}
    </Pinned>
  );
}

const Mark = ({ ok }: { ok: boolean }) =>
  ok ? (
    <span className="mt-[3px] grid size-5 shrink-0 place-items-center bg-ok text-canvas" aria-label="works">
      <svg viewBox="0 0 8 8" className="size-3.5" fill="none" stroke="currentColor" strokeWidth="1.4" shapeRendering="crispEdges" aria-hidden="true">
        <path d="M1 4l2 2 4-4" />
      </svg>
    </span>
  ) : (
    <span className="mt-[3px] grid size-5 shrink-0 place-items-center border-2 border-amber text-amber" aria-label="not yet">
      <span className="block h-[2px] w-2 bg-amber" />
    </span>
  );

export function HonestScene({ works, notYet }: { works: string[]; notYet: string[] }) {
  const [ref, seen] = useInView<HTMLDivElement>(0.12);
  const col = (title: string, sub: string, list: string[], ok: boolean, cls: string) => (
    <div className={`pix border bg-surface p-5 md:p-8 ${ok ? "border-ok/40" : "border-line-strong"}`}>
      <div className="mb-5 flex items-baseline justify-between gap-4 border-b border-line pb-4">
        <h3 className={`font-display text-[28px] font-extrabold leading-none tracking-[-0.03em] md:text-[36px] ${cls}`}>{title}</h3>
        <span className="font-mono text-[13px] tabular-nums text-muted">{list.length}</span>
      </div>
      <p className="mb-4 text-[14px] text-muted">{sub}</p>
      <ul>
        {list.map((w, i) => (
          <li key={w} className="hb-in flex gap-3 border-t border-line py-3 text-[15px] leading-snug first:border-t-0 md:text-[16px]" style={{ transitionDelay: `${i * 70}ms` }}>
            <Mark ok={ok} />
            <span>{w}</span>
          </li>
        ))}
      </ul>
    </div>
  );
  return (
    <section id="honest" className="relative border-t border-line py-20 md:py-32">
      <div className="mx-auto w-full max-w-[1240px] px-5 sm:px-8">
        <h2 className="max-w-[18ch] border-l-4 border-ok pl-4 font-display text-[32px] font-extrabold leading-[1.02] tracking-[-0.035em] md:text-[clamp(40px,5vw,64px)]">What works, and what does not yet.</h2>
        <p className="mt-5 max-w-[60ch] pl-5 text-[17px] text-muted">zOS is one person&apos;s project. This is where it really stands.</p>
        <div ref={ref} className={`mt-10 grid gap-5 lg:grid-cols-[7fr_5fr] lg:items-start md:mt-14 ${seen ? "is-seen" : ""}`}>
          {col("Works today", "Tested in QEMU on x86_64.", works, true, "text-ok")}
          <div className="lg:mt-16">{col("Not yet", "Known gaps, in the open.", notYet, false, "text-amber")}</div>
        </div>
        <p className="mt-8 font-mono text-[12px] text-muted">psst: type &quot;panic&quot; anywhere on this page.</p>
      </div>
    </section>
  );
}
