"use client";

import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "@/lib/hooks";
import "@/components/home/hero.css";

const W = 1440;
const H = 810;
const BLOCKS = [64, 48, 32, 24, 16, 12, 8, 6, 4, 3, 2, 1];
const DECODE_AT = 0.46;

const LOG: [string, string][] = [
  ["", "boot.s: long mode, 4 GiB identity map"],
  ["ok", "Starting kernel"],
  ["", "heap: 44091 KiB at 0xffff800000a00000"],
  ["", "GDT + TSS loaded"],
  ["", "IDT: 256 gates, int 0x80 -> syscall"],
  ["", "acpi: found MADT, 4 local APICs"],
  ["ok", "Memory manager ready (4 CPU cores)"],
  ["ok", "Display initialised"],
  ["", "pci: 00:03.0 8086:100e  e1000"],
  ["ok", "Input devices online"],
  ["ok", "Sound card online"],
  ["ok", "Network adapter online"],
  ["ok", "Filesystem: restored"],
  ["ok", "Starting desktop"],
];

const PHASES = [
  { name: "firmware", at: 0, text: "The machine powers on. Nothing here is zOS yet." },
  { name: "bootloader", at: 0.1, text: "GRUB loads the kernel image and hands over control with the Multiboot2 handshake." },
  { name: "kernel", at: 0.2, text: "boot.s climbs into 64-bit long mode and calls kernel_main. The heap, GDT, IDT and interrupts come up first." },
  { name: "drivers", at: 0.32, text: "ACPI wakes the other cores, then the input, sound, network and disk drivers register themselves." },
  { name: "framebuffer", at: 0.46, text: "The kernel owns the screen: a flat array of pixels. Everything you see is drawn into it by software." },
  { name: "desktop", at: 0.82, text: "Desktop::run starts and never returns. Windows, a panel, a launcher and a terminal, all drawn pixel by pixel." },
];

const CALLOUTS = [
  { x: 24, y: 28, label: "Terminal", note: "runs commands, talks to the kernel", dx: -1 },
  { x: 62, y: 60, label: "Files", note: "FAT32 and the in-memory filesystem", dx: 1 },
  { x: 80, y: 34, label: "Notes", note: "an editor drawn by the same window manager", dx: 1 },
  { x: 18, y: 96, label: "Panel", note: "workspaces, task list, clock", dx: -1 },
];

const lerp = (a: number, b: number, t: number) => a + (b - a) * Math.min(1, Math.max(0, t));
const seg = (p: number, a: number, b: number) => Math.min(1, Math.max(0, (p - a) / (b - a)));

export function BootScroll() {
  const section = useRef<HTMLElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const img = useRef<HTMLImageElement | null>(null);
  const lastBlock = useRef(-1);
  const [pRaw, setP] = useState(0);
  const reduced = useReducedMotion();
  const p = reduced ? 1 : pRaw;

  useEffect(() => {
    const image = new Image();
    image.src = "/screens/desk-hd.png";
    img.current = image;
    if (reduced) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const el = section.current;
      if (!el) return;
      const rect = el.getBoundingClientRect();
      const span = el.offsetHeight - window.innerHeight;
      setP(Math.min(1, Math.max(0, -rect.top / span)));
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", on, { passive: true });
    window.addEventListener("resize", on);
    return () => {
      window.removeEventListener("scroll", on);
      window.removeEventListener("resize", on);
      if (raf) cancelAnimationFrame(raf);
    };
  }, [reduced]);

  const decode = Math.min(1, Math.max(0, (p - 0.42) / 0.36));
  const bi = Math.min(BLOCKS.length - 1, Math.floor(decode * BLOCKS.length));

  useEffect(() => {
    const c = canvas.current;
    const image = img.current;
    if (!c || !image) return;
    const draw = () => {
      const g = c.getContext("2d")!;
      g.imageSmoothingEnabled = false;
      g.clearRect(0, 0, W, H);
      if (p < 0.42) return;
      const b = BLOCKS[bi];
      const sw = Math.max(1, Math.ceil(W / b));
      const sh = Math.max(1, Math.ceil(H / b));
      const tiny = document.createElement("canvas");
      tiny.width = sw;
      tiny.height = sh;
      tiny.getContext("2d")!.drawImage(image, 0, 0, sw, sh);
      g.drawImage(tiny, 0, 0, sw, sh, 0, 0, sw * b, sh * b);
    };
    if (image.complete) draw();
    else image.onload = draw;
    lastBlock.current = bi;
  }, [bi, p]);

  const phaseIdx = PHASES.reduce((a, ph, i) => (p >= ph.at ? i : a), 0);
  const phase = PHASES[phaseIdx];
  const lines = Math.min(LOG.length, Math.floor((p / 0.4) * (LOG.length + 1)));
  const textOpacity = p < 0.4 ? 1 : Math.max(0, 1 - (p - 0.4) / 0.12);
  const tSec = (p * 4.2).toFixed(3);
  const callouts = p > 0.86 ? Math.min(CALLOUTS.length, Math.ceil((p - 0.86) / 0.035)) : 0;

  return (
    <section ref={section} className="relative" style={{ height: reduced ? "auto" : "480vh" }} aria-label="Scroll to boot zOS">
      <div className={reduced ? "py-16" : "sticky top-16 flex h-[calc(100svh-4rem)] flex-col justify-center"}>
        <div className="mx-auto w-full max-w-[1200px] px-4 sm:px-6">
          <div className="mb-4 flex flex-wrap items-end justify-between gap-3 font-mono text-[12px]">
            <div>
              <p className="text-accent">scroll to power on</p>
              <p className="mt-1 text-[22px] font-semibold tracking-tight text-fg sm:text-[28px]">
                T+<span className="tabular-nums">{tSec}</span>s
              </p>
            </div>
            <ol className="flex gap-1.5" aria-label="Boot phases">
              {PHASES.map((ph, i) => (
                <li key={ph.name} className="flex flex-col items-start gap-1.5">
                  <span className={`h-1.5 w-7 transition-colors sm:w-12 ${i <= phaseIdx ? "bg-accent" : "bg-line"}`} />
                  <span className={`hidden transition-colors sm:block ${i === phaseIdx ? "text-fg" : "text-muted"}`}>{ph.name}</span>
                </li>
              ))}
            </ol>
          </div>

          <div className="relative overflow-hidden rounded-md border border-line-strong bg-black shadow-window" style={{ aspectRatio: `${W} / ${H}` }}>
            <canvas ref={canvas} width={W} height={H} className="absolute inset-0 size-full" />
            <div className="absolute inset-0 p-4 font-mono text-[11px] leading-[1.7] sm:p-8 sm:text-[14px]" style={{ opacity: textOpacity }}>
              <div className="flex h-full flex-col justify-end overflow-hidden">
                {LOG.slice(0, lines).map(([tag, text], i) => (
                  <div key={i} className="flex gap-3 text-[#d8dbe6]">
                    <span className={`w-14 shrink-0 whitespace-nowrap ${tag ? "text-[#7ee2a8]" : "text-[#6b7080]"}`}>{tag ? "[ ok ]" : "      "}</span>
                    <span>{text}</span>
                  </div>
                ))}
                {lines > 0 && lines < LOG.length && <span className="caret-blink" />}
              </div>
            </div>
            {p > 0.8 && p <= 0.86 && <div className="pointer-events-none absolute inset-0 bg-white/10" />}
            {CALLOUTS.slice(0, callouts).map((c) => (
              <div key={c.label} className="callout absolute z-10" style={{ left: `${c.x}%`, top: `${c.y}%` }}>
                <span className="absolute -left-1.5 -top-1.5 size-3 rounded-full bg-accent ring-4 ring-accent/30" />
                <div
                  className={`absolute top-0 hidden w-48 border border-accent bg-canvas/95 p-2.5 font-mono text-[11px] leading-snug sm:block ${c.dx < 0 ? "right-4 text-right" : "left-4"}`}
                >
                  <b className="text-accent">{c.label}</b>
                  <br />
                  <span className="text-muted">{c.note}</span>
                </div>
              </div>
            ))}
            <div className="pointer-events-none absolute inset-0 [background:repeating-linear-gradient(0deg,rgb(0_0_0/0.14)_0_1px,transparent_1px_3px)]" />
          </div>

          <div className="mt-5 grid gap-2 sm:grid-cols-[auto_1fr] sm:items-baseline sm:gap-6">
            <p className="font-mono text-[12px] uppercase text-accent">{phase.name}</p>
            <p key={phase.name} className="rise max-w-2xl text-[16px] leading-relaxed text-muted sm:text-[18px]">
              {phase.text}
            </p>
          </div>
        </div>
      </div>
    </section>
  );
}
