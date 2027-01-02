"use client";

import { lerp } from "./Pinned";

const steps = [
  { ring: 3, title: "A user program calls the kernel", code: "mov eax, <number>\nint 0x80", text: "The program puts the system call number in a register and raises software interrupt 0x80. It cannot jump into the kernel directly: ring 3 code is not allowed to touch kernel memory." },
  { ring: 0, title: "The CPU switches rings", code: "IDT[0x80] -> gate\nrsp = TSS.rsp0", text: "The interrupt descriptor table has a gate for vector 0x80. The CPU looks up the kernel stack in the TSS, switches to it, pushes the old state and enters ring 0." },
  { ring: 0, title: "The kernel does the work", code: "handler(eax, ...)", text: "The handler reads the number and arguments, checks them, and does the job: print to the terminal, open a file, exit. User pointers are validated before they are used." },
  { ring: 3, title: "iretq returns to the program", code: "iretq", text: "The kernel puts the result in a register and executes iretq. The CPU restores the user stack and flags, drops back to ring 3, and the program carries on after the int instruction." },
];

const R = [124, 82, 38, 124];
const A = [-90, -40, 30, 100];

export function Syscall({ p }: { p: number }) {
  const s = p * 3;
  const i = Math.min(2, Math.floor(s));
  const t = s - i;
  const ease = t * t * (3 - 2 * t);
  const r = lerp(R[i], R[i + 1], ease);
  const a = lerp(A[i], A[i + 1], ease);
  const step = Math.min(3, Math.floor(p * 4));
  const cur = steps[step];
  const inner = r < 90;
  const x = 150 + Math.cos((a * Math.PI) / 180) * r;
  const y = 150 + Math.sin((a * Math.PI) / 180) * r;
  const trail = Array.from({ length: 14 }, (_, k) => {
    const q = Math.max(0, s - k * 0.045);
    const j = Math.min(2, Math.floor(q));
    const e = q - j;
    const ee = e * e * (3 - 2 * e);
    const rr = lerp(R[j], R[j + 1], ee);
    const aa = lerp(A[j], A[j + 1], ee);
    return [150 + Math.cos((aa * Math.PI) / 180) * rr, 150 + Math.sin((aa * Math.PI) / 180) * rr];
  });

  return (
    <div className="grid h-full items-center gap-6 md:gap-10 lg:grid-cols-2">
      <div className="relative mx-auto aspect-square max-h-full w-full max-w-[min(420px,42vh)] lg:max-h-[58vh] lg:max-w-[440px]">
        <svg viewBox="0 0 300 300" className="size-full" role="img" aria-label="Diagram of ring 3 around ring 0">
          <circle cx="150" cy="150" r="140" fill="color-mix(in srgb, var(--c-accent) 6%, transparent)" stroke="var(--c-line-strong)" strokeDasharray="3 5" style={{ transform: `scale(${1 + (inner ? 0 : 0.015)})`, transformOrigin: "150px 150px", transition: "transform .3s" }} />
          <circle cx="150" cy="150" r="82" fill={`color-mix(in srgb, var(--c-accent) ${inner ? 26 : 12}%, transparent)`} stroke="var(--c-accent)" style={{ transition: "fill .3s" }} />
          <circle cx="150" cy="150" r="38" fill="none" stroke="var(--c-accent)" strokeDasharray="2 4" opacity={inner ? 0.9 : 0.25} />
          <text x="150" y="22" textAnchor="middle" className="fill-muted font-mono text-[9px]">ring 3 - user programs</text>
          <text x="150" y="147" textAnchor="middle" className="fill-fg font-mono text-[10px]">ring 0</text>
          <text x="150" y="160" textAnchor="middle" className="fill-muted font-mono text-[8px]">kernel</text>
          {trail.map((q, k) => (
            <rect key={k} x={q[0] - 3} y={q[1] - 3} width="6" height="6" fill="var(--c-accent)" opacity={0.55 - k * 0.04} shapeRendering="crispEdges" />
          ))}
          <rect x={x - 7} y={y - 7} width="14" height="14" fill={inner ? "var(--c-accent)" : "var(--c-fg)"} shapeRendering="crispEdges" />
          <rect x={x - 13} y={y - 13} width="26" height="26" fill="none" stroke={inner ? "var(--c-accent)" : "var(--c-fg)"} opacity="0.4" shapeRendering="crispEdges" />
        </svg>
      </div>
      <div>
        <div className="pix border border-line bg-surface p-5 md:p-6">
          <div key={step} className="rise">
            <p className="font-mono text-[12px] text-accent">
              step {step + 1}/4 - ring {cur.ring}
            </p>
            <h3 className="mt-2 font-display text-[22px] font-bold tracking-[-0.02em] md:text-[26px]">{cur.title}</h3>
            <pre className="mt-3 bg-raised px-3 py-2 font-mono text-[13px] leading-relaxed text-fg">{cur.code}</pre>
            <p className="mt-3 text-[14px] leading-relaxed text-muted md:text-[15px]">{cur.text}</p>
          </div>
        </div>
        <div className="mt-4 flex gap-1.5" aria-hidden="true">
          {steps.map((_, k) => (
            <span key={k} className={`h-1.5 flex-1 transition-colors ${k <= step ? "bg-accent" : "bg-line"}`} />
          ))}
        </div>
      </div>
    </div>
  );
}
