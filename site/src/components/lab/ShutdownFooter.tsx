"use client";

import Link from "next/link";
import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "@/lib/hooks";
import { footerGroups, site } from "@/lib/site";
import { PixelWord } from "./PixelWord";

const STEPS = [
  ["ok", "Stopping desktop"],
  ["ok", "Closing 3 windows"],
  ["ok", "Syncing disks"],
  ["ok", "Unmounting /mnt"],
  ["ok", "Network adapter down"],
  ["ok", "Parking 3 application processors"],
  ["", "System halted. It is now safe to close this tab."],
];

export function ShutdownFooter() {
  const box = useRef<HTMLElement>(null);
  const [nRaw, setN] = useState(0);
  const reduce = useReducedMotion();
  const n = reduce ? STEPS.length : nRaw;
  const [started, setStarted] = useState(false);

  useEffect(() => {
    const el = box.current!;
    if (reduce) return;
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) {
          setStarted(true);
          io.disconnect();
        }
      },
      { threshold: 0.3 },
    );
    io.observe(el);
    return () => io.disconnect();
  }, [reduce]);

  useEffect(() => {
    if (!started) return;
    const id = window.setInterval(() => {
      setN((v) => {
        if (v >= STEPS.length) {
          window.clearInterval(id);
          return v;
        }
        return v + 1;
      });
    }, 420);
    return () => window.clearInterval(id);
  }, [started]);

  const done = n >= STEPS.length;

  return (
    <footer ref={box} className="relative overflow-hidden border-t border-line bg-black text-[#d8dbe6]">
      <div className="pixrule absolute inset-x-0 top-0" aria-hidden="true" />
      <div className="mx-auto max-w-[1200px] px-4 py-16 sm:px-6 sm:py-24">
        <div className="grid gap-14 lg:grid-cols-[1.1fr_1fr]">
          <div>
            <p className="font-mono text-[12px] text-[#8f9bff]">shutdown</p>
            <div className="mt-4 min-h-[13rem] font-mono text-[12.5px] leading-[1.9] sm:text-[14px]" aria-live="polite">
              {STEPS.slice(0, n).map(([tag, text], i) => (
                <div key={i} className="boot-line flex gap-3">
                  <span className={`w-14 shrink-0 whitespace-nowrap ${tag ? "text-[#7ee2a8]" : ""}`}>{tag ? "[ ok ]" : ""}</span>
                  <span className={tag ? "" : "text-[#8f9bff]"}>{text}</span>
                </div>
              ))}
              {!done && started && <span className="caret-blink" />}
            </div>
            <button
              type="button"
              onClick={() => window.scrollTo({ top: 0, behavior: "smooth" })}
              className={`pix mt-6 bg-[#8f9bff] px-5 py-3 font-mono text-[13px] font-medium text-black transition-all duration-500 hover:bg-white ${done ? "translate-y-0 opacity-100" : "pointer-events-none translate-y-3 opacity-0"}`}
            >
              Reboot (back to top)
            </button>
          </div>
          <div className="grid grid-cols-3 gap-6">
            {footerGroups.map((g) => (
              <div key={g.title}>
                <p className="mb-3 font-mono text-[11px] uppercase text-[#6b7080]">{g.title}</p>
                <ul className="space-y-2">
                  {g.links.map((l) => (
                    <li key={l.href}>
                      {l.external ? (
                        <a href={l.href} className="group flex gap-2 text-[14px] transition-colors hover:text-[#8f9bff]" {...(l.href.startsWith("http") ? { target: "_blank", rel: "noreferrer" } : {})}>
                          <span className="font-mono text-[#6b7080] transition-transform group-hover:translate-x-1">&gt;</span>
                          {l.label}
                        </a>
                      ) : (
                        <Link href={l.href} className="group flex gap-2 text-[14px] transition-colors hover:text-[#8f9bff]">
                          <span className="font-mono text-[#6b7080] transition-transform group-hover:translate-x-1">&gt;</span>
                          {l.label}
                        </Link>
                      )}
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        </div>

        <div className={`mt-16 transition-opacity duration-1000 ${done ? "opacity-100" : "opacity-20"}`}>
          <PixelWord className="max-w-[420px]" />
        </div>

        <div className="mt-10 flex flex-col gap-2 border-t border-[#262a36] pt-6 font-mono text-[12px] text-[#6b7080] sm:flex-row sm:justify-between">
          <p>zOS v{site.version} - an independent hobby project, not related to IBM or its z/OS.</p>
          <p>
            © 2026 zOS, grown at{" "}
            <a href="https://zerogrove.com" target="_blank" rel="noreferrer" className="underline decoration-[#262a36] underline-offset-4 transition-colors hover:text-[#8f9bff]">
              Zerogrove
            </a>
            . Open source, built in Rust.
          </p>
        </div>
      </div>
    </footer>
  );
}
