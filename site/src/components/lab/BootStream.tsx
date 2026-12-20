"use client";

import { useEffect, useState } from "react";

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

export function BootStream() {
  const [lines, setLines] = useState<{ id: number; text: string }[]>(() => LOG.slice(0, 10).map((text, id) => ({ id, text })));

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let n = 10;
    const id = window.setInterval(() => {
      setLines((l) => [...l.slice(-13), { id: n, text: LOG[n % LOG.length] }]);
      n++;
    }, 650);
    return () => window.clearInterval(id);
  }, []);

  return (
    <div className="font-mono text-[12px] leading-[1.75]" aria-hidden="true">
      <div className="mb-2 flex items-center justify-between text-muted">
        <span>kernel log</span>
        <span>looping excerpt</span>
      </div>
      <div className="h-[15.5rem] overflow-hidden [mask-image:linear-gradient(to_bottom,transparent,black_35%)]">
        <div className="flex h-full flex-col justify-end">
          {lines.map((l, i) => (
            <div key={l.id} className="boot-line flex gap-2 whitespace-nowrap" style={{ opacity: 0.35 + (i / lines.length) * 0.65 }}>
              <span className="text-muted">{String((l.id * 0.0137).toFixed(4)).padStart(8, " ")}</span>
              <span className={/online|ready|restored|Starting/.test(l.text) ? "text-accent" : "text-fg"}>{l.text}</span>
            </div>
          ))}
          <div className="flex gap-2">
            <span className="text-muted">{"        "}</span>
            <span className="caret-blink" />
          </div>
        </div>
      </div>
    </div>
  );
}
