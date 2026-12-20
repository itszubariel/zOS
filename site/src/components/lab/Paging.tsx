"use client";

import { useState } from "react";
import { seg } from "./Pinned";

const presets: [string, string][] = [
  ["user program", "0x0000000000400000"],
  ["user stack", "0x00007fffffffe000"],
  ["kernel", "0xffff800000001000"],
  ["not canonical", "0x0001000000000000"],
];

const names = ["PML4", "PDPT", "PD", "PT"];
const tones = ["var(--c-accent)", "var(--c-cyan)", "var(--c-pink)", "var(--c-amber)"];

function parse(text: string) {
  const t = text.replace(/[_\s]/g, "").replace(/^0x/i, "");
  if (!/^[0-9a-f]{1,16}$/i.test(t)) return null;
  return BigInt("0x" + t);
}

export function Paging({ p }: { p: number }) {
  const [custom, setCustom] = useState<string | null>(null);
  const q = Math.min(3, Math.floor(p * 4));
  const local = p * 4 - q;
  const text = custom ?? presets[q][1];
  const lit = custom !== null ? 5 : local < 0.08 ? -1 : Math.min(5, Math.floor(seg(local, 0.08, 0.8) * 6));
  const v = parse(text);
  const idx =
    v === null
      ? null
      : [Number((v >> BigInt(39)) & BigInt(511)), Number((v >> BigInt(30)) & BigInt(511)), Number((v >> BigInt(21)) & BigInt(511)), Number((v >> BigInt(12)) & BigInt(511))];
  const off = v === null ? 0 : Number(v & BigInt(4095));
  const top = v === null ? 0 : Number(v >> BigInt(48));
  const bit47 = v === null ? 0 : Number((v >> BigInt(47)) & BigInt(1));
  const canonical = v !== null && (bit47 === 1 ? top === 0xffff : top === 0);
  const hex = (n: number, d = 3) => "0x" + n.toString(16).padStart(d, "0");
  const bits = v === null ? "" : v.toString(2).padStart(64, "0");

  return (
    <div className="flex h-full flex-col justify-center gap-5">
      <div className="flex flex-col gap-3 sm:flex-row sm:items-center">
        <label className="flex-1">
          <span className="sr-only">Virtual address in hexadecimal</span>
          <input
            value={text}
            onChange={(e) => setCustom(e.target.value)}
            spellCheck={false}
            className="w-full rounded-sm border border-line-strong bg-surface px-4 py-3 font-mono text-[15px] text-fg outline-none transition-colors focus:border-accent"
          />
        </label>
        <div className="flex flex-wrap gap-2">
          {presets.map(([n, a], i) => (
            <button
              key={n}
              onClick={() => setCustom(custom === a ? null : a)}
              className={`rounded-full border px-3 py-1 font-mono text-[12px] transition-colors ${text === a ? "border-accent text-accent" : "border-line text-muted hover:border-line-strong hover:text-fg"}`}
            >
              {i + 1} {n}
            </button>
          ))}
        </div>
      </div>

      {v === null ? (
        <p className="font-mono text-[13px] text-danger">Not a hex number. Up to 16 hex digits.</p>
      ) : (
        <>
          <div className="overflow-x-auto">
            <div className="min-w-[640px]">
              <div className="flex font-mono text-[11px] text-muted">
                <div className="w-[25%]">63:48 sign extension</div>
                <div className="flex-1 text-center">47:39</div>
                <div className="flex-1 text-center">38:30</div>
                <div className="flex-1 text-center">29:21</div>
                <div className="flex-1 text-center">20:12</div>
                <div className="w-[17%] text-right">11:0</div>
              </div>
              <div className="mt-1 flex gap-1 font-mono text-[12px]">
                <div className={`flex w-[25%] flex-col rounded-sm border px-2 py-2 transition-colors ${canonical ? "border-line bg-surface" : "border-danger bg-danger/10"}`}>
                  <span className="break-all tabular-nums">{bits.slice(0, 16).replace(/(.{4})/g, "$1 ")}</span>
                  <span className={canonical ? "text-ok" : "text-danger"}>{canonical ? "canonical" : "must equal bit 47"}</span>
                </div>
                {(idx ?? [0, 0, 0, 0]).map((n, i) => (
                  <div key={i} className={`relative flex flex-1 flex-col overflow-hidden rounded-sm border px-2 py-2 transition-all duration-300 ${lit === i ? "scale-[1.07]" : "border-line bg-surface"}`} style={{ borderColor: lit === i ? tones[i] : undefined, background: lit === i ? `color-mix(in srgb, ${tones[i]} 22%, transparent)` : undefined }}>
                    <span className="absolute inset-x-0 top-0 h-[3px]" style={{ background: tones[i], opacity: lit >= i ? 1 : 0.25 }} />
                    <span className="text-muted">{names[i]}[</span>
                    <span key={`${text}-${n}`} className="num-pop text-lg font-semibold tabular-nums">{n}</span>
                    <span className="text-muted">]  {hex(n)}</span>
                  </div>
                ))}
                <div className={`flex w-[17%] flex-col rounded-sm border px-2 py-2 transition-all duration-300 ${lit === 4 ? "scale-[1.05] border-accent bg-accent/15" : "border-line bg-surface"}`}>
                  <span className="text-muted">offset</span>
                  <span className="text-lg font-semibold tabular-nums">{off}</span>
                  <span className="text-muted">{hex(off)}</span>
                </div>
              </div>
            </div>
          </div>

          <div className="overflow-x-auto">
            <ol className="flex min-w-[640px] items-stretch font-mono text-[12px]">
              {["CR3", ...names, "frame + offset"].map((n, i) => (
                <li key={n} className="flex flex-1 items-center">
                  <div className={`flex-1 rounded-sm border px-3 py-3 text-center transition-all duration-300 ${canonical && lit >= i - 1 ? (lit === i - 1 ? "border-accent bg-accent/15 text-fg" : "border-line-strong bg-surface text-fg") : "border-line bg-surface text-muted"}`}>
                    {n}
                  </div>
                  {i < 5 && (
                    <svg width="22" height="14" viewBox="0 0 22 14" className={`shrink-0 transition-colors duration-300 ${canonical && lit >= i ? "text-accent" : "text-line-strong"}`}>
                      <path d="M0 7h18" fill="none" stroke="currentColor" strokeWidth="1.5" className={canonical && lit === i ? "flow" : ""} />
                      <path d="M13 2l6 5-6 5" fill="none" stroke="currentColor" strokeWidth="1.5" />
                    </svg>
                  )}
                </li>
              ))}
            </ol>
          </div>
          <p className="max-w-3xl text-[13px] leading-relaxed text-muted md:text-[14px]">
            {canonical
              ? "Four levels of 512-entry tables, each indexed by nine bits, then the low 12 bits are added to the physical frame. The kernel is identity-mapped; every user process gets page tables of its own."
              : "The CPU raises a general protection fault: in 48-bit mode, bits 63 to 48 must be copies of bit 47. Addresses in the gap between the two halves can never be mapped."}
          </p>
        </>
      )}
      <p className="font-mono text-[11px] text-muted">{custom === null ? "scroll to walk four addresses, or type your own" : "your address - click it again to go back to scrolling"}</p>
    </div>
  );
}
