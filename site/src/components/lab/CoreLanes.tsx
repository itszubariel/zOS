"use client";

import { seg } from "./Pinned";

const TONES = ["var(--c-accent)", "var(--c-cyan)", "var(--c-pink)", "var(--c-amber)"];
const JOBS = Array.from({ length: 32 }, (_, i) => 0.6 + (((i * 7919 + 13) % 17) / 17) * 1.1);

type Seg = { job: number; start: number; dur: number };

function schedule(n: number) {
  const free = Array.from({ length: n }, () => 0);
  const lanes: Seg[][] = Array.from({ length: n }, () => []);
  JOBS.forEach((dur, job) => {
    let k = 0;
    for (let i = 1; i < n; i++) if (free[i] < free[k]) k = i;
    lanes[k].push({ job, start: free[k], dur });
    free[k] += dur;
  });
  return { lanes, end: Math.max(...free) };
}

const one = schedule(1);
const four = schedule(4);

function Lanes({ title, plan, t, many }: { title: string; plan: ReturnType<typeof schedule>; t: number; many: boolean }) {
  const done = t >= plan.end;
  return (
    <div className="rounded-md border border-line bg-surface p-4 md:p-5">
      <div className="mb-3 flex items-baseline justify-between font-mono text-[12px]">
        <span className="font-semibold text-fg">{title}</span>
        <span className="text-muted">{done ? <span className="done-pop text-ok">done at {plan.end.toFixed(1)} s</span> : `${Math.min(t, plan.end).toFixed(1)} s`}</span>
      </div>
      <div className="space-y-2">
        {plan.lanes.map((lane, li) => (
          <div key={li} className="relative h-6 overflow-hidden rounded-sm bg-raised md:h-7">
            {lane.map((s) => {
              const w = Math.min(s.dur, Math.max(0, t - s.start));
              if (w <= 0) return null;
              const running = w < s.dur;
              return (
                <div
                  key={s.job}
                  className={`${running ? "lane-run" : ""} absolute inset-y-0.5 flex items-center overflow-hidden rounded-[2px] px-1 font-mono text-[10px] text-[#0a0b0f]`}
                  style={{ left: `${(s.start / one.end) * 100}%`, width: `${(w / one.end) * 100}%`, background: TONES[many ? li % 4 : s.job % 4] }}
                >
                  {w > 0.9 ? s.job + 1 : ""}
                </div>
              );
            })}
            {many && <span className="absolute right-2 top-1/2 -translate-y-1/2 font-mono text-[10px] text-muted">cpu{li}</span>}
          </div>
        ))}
      </div>
    </div>
  );
}

export function CoreLanes({ p }: { p: number }) {
  const t = seg(p, 0.05, 0.92) * one.end;
  const speed = one.end / four.end;
  const end = t >= one.end;
  return (
    <div className="flex h-full flex-col justify-center gap-4 md:gap-5">
      <Lanes title="1 core" plan={one} t={t} many={false} />
      <Lanes title="4 cores" plan={four} t={t} many />
      <div className="flex flex-wrap items-center gap-x-6 gap-y-1 font-mono text-[12px] text-muted md:text-[13px]">
        <span>32 jobs, same work on both</span>
        {t >= four.end ? (
          <span key="s" className="done-pop text-ok">
            this toy: x{speed.toFixed(2)} faster
          </span>
        ) : (
          <span>racing...</span>
        )}
        {end && <span className="rise">the real kernel (smptest in the terminal) lands around x4 on 4 cores</span>}
      </div>
    </div>
  );
}
