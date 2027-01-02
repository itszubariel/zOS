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

  const decode = seg(p, DECODE_AT, 0.78);
  const bi = Math.min(BLOCKS.length - 1, Math.floor(decode * BLOCKS.length));
  const drawn = p >= DECODE_AT;

  useEffect(() => {
    const c = canvas.current;
    const image = img.current;
    if (!c || !image) return;
    const draw = () => {
      const g = c.getContext("2d")!;
      g.imageSmoothingEnabled = false;
      g.clearRect(0, 0, W, H);
      if (!drawn) return;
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
  }, [bi, drawn]);

  const phaseIdx = PHASES.reduce((a, ph, i) => (p >= ph.at ? i : a), 0);
  const phase = PHASES[phaseIdx];
  const lines = Math.min(LOG.length, Math.floor(seg(p, 0.2, 0.44) * (LOG.length + 1)));
  const textOpacity = p < 0.45 ? 1 : 1 - seg(p, 0.45, 0.58);
  const tSec = (p * 4.2).toFixed(3);
  const callouts = p > 0.86 ? Math.min(CALLOUTS.length, Math.ceil((p - 0.86) / 0.035)) : 0;
  const mem = Math.floor(seg(p, 0.01, 0.08) * 4194304);
  const power = seg(p, 0, 0.03);
  const flat = seg(p, 0.05, 0.85);
  const tf = reduced ? "none" : `perspective(1600px) rotateX(${lerp(9, 0, flat)}deg) rotateY(${lerp(-10, 0, flat)}deg) scaleY(${lerp(0.015, 1, power)})`;
  const countdown = Math.max(0, 5 - Math.floor(seg(p, 0.1, 0.19) * 6));

  return (
    <section ref={section} id="boot" data-stops={reduced ? undefined : "0.08,0.19,0.31,0.45,0.8,1"} className="relative border-b border-line" style={{ height: reduced ? "auto" : "500vh" }} aria-label="Scroll to boot zOS">
      <div className={reduced ? "py-20" : "sticky top-16 flex h-[calc(100svh-4rem)] flex-col justify-center overflow-hidden"}>
        <div className="mx-auto w-full max-w-[1200px] px-4 sm:px-6">
          <div className="mb-4 flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
            <div>
              <p className="text-[15px] text-accent">{reduced ? "From power button to desktop" : "Scroll to power on"}</p>
              <p className="mt-1 font-display text-[clamp(1.8rem,4.5vw,3.2rem)] font-extrabold leading-none tracking-[-0.035em]">
                {phase.name}
                <span className="ml-3 font-mono text-[13px] font-normal tracking-normal text-muted tabular-nums">T+{tSec}s</span>
              </p>
            </div>
            <ol className="flex gap-1.5" aria-label="Boot phases">
              {PHASES.map((ph, i) => (
                <li key={ph.name} className="flex flex-col items-start gap-1.5 font-mono text-[12px]">
                  <span className={`h-2 w-8 transition-colors sm:w-14 ${i < phaseIdx ? "bg-accent" : i === phaseIdx ? "bg-pink" : "bg-line"}`} />
                  <span className={`hidden transition-colors md:block ${i === phaseIdx ? "text-fg" : "text-muted"}`}>{ph.name}</span>
                </li>
              ))}
            </ol>
          </div>

          <div
            className="relative overflow-hidden border-2 border-line-strong bg-black [box-shadow:10px_10px_0_0_color-mix(in_srgb,var(--c-accent)_20%,transparent)]"
            style={{ aspectRatio: `${W} / ${H}`, maxWidth: reduced ? undefined : "calc((100svh - 16rem) * 16 / 9)", marginInline: "auto", transform: tf, transformOrigin: "50% 50%", filter: power < 1 && !reduced ? `brightness(${1 + (1 - power) * 2})` : undefined }}
          >
            <canvas ref={canvas} width={W} height={H} className="absolute inset-0 size-full" />
            <div className="absolute inset-0 p-3 font-mono text-[10px] leading-[1.7] text-[#d8dbe6] sm:p-8 sm:text-[14px]" style={{ opacity: textOpacity }}>
              {p < 0.1 && !reduced && (
                <div>
                  <p className="text-[#cfe3ff]">zOS firmware stub</p>
                  <p className="mt-2">CPU: x86_64, 4 cores</p>
                  <p>
                    Memory test: <span className="tabular-nums">{mem}</span> KiB {mem >= 4194304 ? <span className="text-[#cfe3ff]">OK</span> : null}
                  </p>
                  <p>Boot device: zos.iso</p>
                  <p className="mt-2 text-[#6b7080]">{p > 0.06 ? "Booting..." : ""}</p>
                </div>
              )}
              {p >= 0.1 && p < 0.2 && !reduced && (
                <div className="mx-auto mt-1 max-w-[30rem] sm:mt-6">
                  <p className="text-center">GNU GRUB version 2</p>
                  <div className="mt-2 border border-[#d8dbe6] p-2 sm:mt-4 sm:p-3">
                    <p className="bg-[#d8dbe6] px-2 text-black">zOS (Multiboot2)</p>
                    <p className="px-2 text-[#6b7080]">zOS (safe graphics)</p>
                  </div>
                  <p className="mt-3 text-[#6b7080]">The highlighted entry will boot in {countdown}s.</p>
                </div>
              )}
              {(p >= 0.2 || reduced) && (
                <div className="flex h-full flex-col justify-end overflow-hidden">
                  {LOG.slice(0, reduced ? LOG.length : lines).map(([tag, text], i) => (
                    <div key={i} className="flex gap-3">
                      <span className={`w-10 shrink-0 whitespace-nowrap sm:w-14 ${tag ? "text-[#cfe3ff]" : "text-[#6b7080]"}`}>{tag ? "[ ok ]" : ""}</span>
                      <span className="truncate">{text}</span>
                    </div>
                  ))}
                  {!reduced && lines < LOG.length && <span className="hz-caret" />}
                </div>
              )}
            </div>
            {p > 0.8 && p <= 0.86 && <div className="pointer-events-none absolute inset-0 bg-white/10" />}
            {CALLOUTS.slice(0, callouts).map((c) => (
              <div key={c.label} className="hz-pop absolute z-10" style={{ left: `${c.x}%`, top: `${c.y}%` }}>
                <span className="absolute -left-1.5 -top-1.5 size-3 bg-pink ring-4 ring-pink/30" />
                <div className={`absolute top-0 hidden w-48 border border-pink bg-canvas/95 p-2.5 font-mono text-[11px] leading-snug sm:block ${c.dx < 0 ? "right-4 text-right" : "left-4"}`}>
                  <b className="text-pink">{c.label}</b>
                  <br />
                  <span className="text-muted">{c.note}</span>
                </div>
              </div>
            ))}
            <div className="hz-scan pointer-events-none absolute inset-0" />
          </div>

          <p key={phase.name} className="hz-rise mt-5 max-w-2xl text-[16px] leading-relaxed text-muted sm:text-[18px]">
            {phase.text}
          </p>
        </div>
      </div>
    </section>
  );
}
