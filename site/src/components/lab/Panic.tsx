"use client";

import { useEffect, useRef, useState } from "react";

export function Panic({ version }: { version: string }) {
  const [on, setOn] = useState(false);
  const buf = useRef("");

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (on) {
        if (e.key === "Escape" || e.key === "Enter") setOn(false);
        return;
      }
      if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA")) return;
      buf.current = (buf.current + e.key.toLowerCase()).slice(-5);
      if (buf.current === "panic") setOn(true);
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [on]);

  if (!on) return null;
  return (
    <div className="fixed inset-0 z-[120] overflow-auto bg-[#1b0407] p-6 font-mono text-[13px] leading-relaxed text-[#ffb3b8] sm:p-12" onClick={() => setOn(false)} role="alertdialog" aria-label="Kernel panic">
      <p className="text-xl font-bold text-white">*** KERNEL PANIC ***</p>
      <p className="mt-4">zOS {version}: you typed the magic word on a web page.</p>
      <pre className="mt-6 whitespace-pre-wrap">{`exception: breakpoint (vector 3)
rip: 0xffffffff80041a2c    rsp: 0xffffffff80a3ff40
cs : 0x08                  rflags: 0x0000000000000246

backtrace:
  0: kernel::panic::trigger
  1: site::easter_egg
  2: browser::main_loop

this is a joke - nothing is wrong with your computer.`}</pre>
      <p className="mt-8 text-white">press Esc or click to reboot</p>
    </div>
  );
}
