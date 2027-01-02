"use client";

import { useEffect, useRef, useState } from "react";
import { whileActive } from "@/components/home/heroUtil";

const LOG = [
  "GRUB: loading zos.bin (Multiboot2)",
  "boot.s: long mode, 4 GiB identity map",
  "Starting kernel",
  "heap: 44091 KiB at 0xffff800000a00000",
  "GDT + TSS loaded",
  "IDT: 256 gates, int 0x80 -> syscall",
  "acpi: found MADT, 4 local APICs",
  "smp: cpu1 online",
  "smp: cpu2 online",
  "smp: cpu3 online",
  "Memory manager ready (4 CPU cores)",
  "Display initialised",
  "pci: 00:03.0 8086:100e  e1000",
  "pci: 00:04.0 8086:2415  ac97",
  "Input devices online",
  "Sound card online",
  "net: dhcp lease 10.0.2.15",
  "Network adapter online",
  "ata: disk0 restored",
  "Filesystem: restored",
  "Starting desktop",
  "wm: workspace 1 ready",
];

const SHOWN = 6;

export function BootStream() {
  const [n, setN] = useState(SHOWN);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    return whileActive(root.current!, () => {
      const id = window.setInterval(() => setN((v) => v + 1), 620);
      return () => window.clearInterval(id);
    });
  }, []);

  const rows = Array.from({ length: SHOWN }, (_, i) => n - SHOWN + i);

  return (
    <div ref={root} className="font-mono text-[12px] leading-[1.7]" aria-hidden="true">
      <div className="mb-2 flex items-center justify-between text-muted">
        <span>kernel log</span>
        <span className="flex items-center gap-1.5">
          <span className="size-1.5 bg-pink" />
          live excerpt
        </span>
      </div>
      <div className="h-[6.6rem] overflow-hidden [mask-image:linear-gradient(to_bottom,transparent,black_40%)]">
        <div className="flex h-full flex-col justify-end">
          {rows.map((id, i) => {
            const text = LOG[id % LOG.length];
            const ok = /online|ready|restored|Starting/.test(text);
            return (
              <div key={id} className="flex gap-2 whitespace-nowrap" style={{ opacity: 0.3 + (i / rows.length) * 0.7 }}>
                <span className="w-[4.6rem] shrink-0 text-right text-muted tabular-nums">{(id * 0.0137).toFixed(4)}</span>
                <span className={`truncate ${ok ? "text-accent" : "text-fg"}`}>{text}</span>
              </div>
            );
          })}
          <div className="flex gap-2">
            <span className="w-[4.6rem] shrink-0" />
            <span className="hz-caret" />
          </div>
        </div>
      </div>
    </div>
  );
}
