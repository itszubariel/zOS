"use client";

import { useCallback, useEffect, useState } from "react";

type Probe = { key: string; name: string; what: string; url: string; kind: "same" | "remote"; now?: string };
type Result = { state: "checking" | "up" | "down"; ms?: number; code?: number };

const cell = {
  checking: "bg-accent/40 animate-pulse motion-reduce:animate-none",
  up: "bg-accent",
  down: "border-2 border-fg bg-transparent",
};

type Day = { up: number; total: number };
type Series = { days: Day[]; up: number; total: number; since: number | null; last: { t: number; ok: 0 | 1; ms: number } | null };
type History = { configured: boolean; error?: boolean; start?: number; days?: number; probes?: Record<string, Series> };

const DAY = 86_400_000;

function pct(up: number, total: number) {
  return total ? Math.round((up / total) * 1000) / 10 : null;
}

function Strip({ s, start }: { s: Series | undefined; start: number }) {
  const days = s?.days ?? Array.from({ length: 30 }, () => ({ up: 0, total: 0 }));
  return (
    <div className="flex gap-[2px]" aria-hidden="true">
      {days.map((d, i) => {
        const when = new Date(start + i * DAY).toLocaleDateString();
        const full = d.total > 0 && d.up === d.total;
        const none = d.total === 0;
        return (
          <span
            key={i}
            title={none ? `${when}: no data` : `${when}: ${pct(d.up, d.total)}% of ${d.total} checks answered`}
            className={`h-6 flex-1 ${none ? "bg-line" : full ? "bg-accent" : "border-2 border-fg"}`}
          />
        );
      })}
    </div>
  );
}

const label = { checking: "Checking", up: "Reachable", down: "Unreachable" };

export function StatusBoard({ probes }: { probes: Probe[] }) {
  const [res, setRes] = useState<Record<string, Result>>({});
  const [at, setAt] = useState<string | null>(null);
  const [hist, setHist] = useState<History | null>(null);

  const run = useCallback(async () => {
    setRes(Object.fromEntries(probes.map((p) => [p.key, { state: "checking" as const }])));
    await Promise.all(
      probes.map(async (p) => {
        const t0 = performance.now();
        try {
          const r = await fetch(p.url, p.kind === "remote" ? { mode: "no-cors", cache: "no-store" } : { cache: "no-store" });
          const ms = Math.round(performance.now() - t0);
          const ok = p.kind === "remote" ? true : r.ok;
          setRes((s) => ({ ...s, [p.key]: { state: ok ? "up" : "down", ms, code: p.kind === "same" ? r.status : undefined } }));
        } catch {
          setRes((s) => ({ ...s, [p.key]: { state: "down" } }));
        }
      }),
    );
    setAt(new Date().toLocaleTimeString());
  }, [probes]);

  useEffect(() => {
    const first = window.setTimeout(run, 0);
    const id = window.setInterval(() => {
      if (!document.hidden) run();
    }, 60000);
    return () => {
      window.clearTimeout(first);
      window.clearInterval(id);
    };
  }, [run]);

  useEffect(() => {
    let live = true;
    const load = () =>
      fetch("/api/status/history", { cache: "no-store" })
        .then((r) => r.json() as Promise<History>)
        .then((h) => live && setHist(h))
        .catch(() => live && setHist({ configured: true, error: true }));
    load();
    const id = window.setInterval(() => {
      if (!document.hidden) load();
    }, 120000);
    return () => {
      live = false;
      window.clearInterval(id);
    };
  }, []);

  const list = probes.map((p) => res[p.key]?.state ?? "checking");
  const up = list.filter((s) => s === "up").length;
  const down = list.filter((s) => s === "down").length;
  const busy = list.includes("checking");
  const series = hist?.probes ?? {};
  const all = Object.values(series);
  const total = all.reduce((a, v) => a + v.total, 0);
  const good = all.reduce((a, v) => a + v.up, 0);
  const overall = pct(good, total);
  const since = all.reduce<number>((a, v) => (v.since && (a === 0 || v.since < a) ? v.since : a), 0);
  const start = hist?.start ?? 0;

  return (
    <div>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-3 border border-line-strong bg-surface p-4 pix">
        <div className="flex gap-1" aria-hidden="true">
          {probes.map((p) => (
            <span key={p.key} className={`size-3 ${cell[res[p.key]?.state ?? "checking"]}`} />
          ))}
        </div>
        <p className="text-[15px]" role="status" aria-live="polite">
          {busy ? "Checking from your browser" : down === 0 ? `All ${up} checks reachable` : `${down} of ${probes.length} checks failed`}
        </p>
        <div className="ml-auto flex items-center gap-4">
          {at && <p className="text-[13px] text-muted">Last check {at}</p>}
          <button
            type="button"
            onClick={run}
            disabled={busy}
            className="h-9 border border-line-strong px-3 text-[14px] font-medium text-fg transition-transform hover:border-accent hover:text-accent active:translate-y-0.5 disabled:opacity-50"
          >
            Check again
          </button>
        </div>
      </div>

      <div className="mt-6 border border-line bg-surface p-5 md:p-6">
        <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2">
          <h3 className="font-display text-[22px] font-bold tracking-[-0.03em]">Uptime, last 30 days</h3>
          <p className="font-mono text-[13px] text-muted">
            {hist === null
              ? "loading"
              : !hist.configured
                ? "history is not set up yet"
                : hist.error
                  ? "history is unavailable right now"
                  : overall === null
                    ? "no samples yet"
                    : `${overall}% of ${total} checks answered${since ? `, since ${new Date(since).toLocaleDateString()}` : ""}`}
          </p>
        </div>
        <p className="mt-2 max-w-[62ch] text-[14px] text-muted">
          A server checks every endpoint below every five minutes and keeps the result. Each bar is one day: solid when every check answered, outlined when
          some failed, grey when there is no data.
        </p>
      </div>

      <ul className="mt-6 grid gap-px border border-line bg-line md:grid-cols-2">
        {probes.map((p) => {
          const r = res[p.key] ?? { state: "checking" as const };
          return (
            <li key={p.key} className="bg-surface p-5 md:p-6">
              <div className="flex items-start justify-between gap-4">
                <h3 className="break-all font-mono text-[15px] font-medium">{p.name}</h3>
                <span className="flex shrink-0 items-center gap-2 text-[13px] text-muted">
                  <span className={`size-2.5 ${cell[r.state]}`} aria-hidden="true" />
                  {label[r.state]}
                </span>
              </div>
              <p className="mt-2 text-[15px] text-muted">{p.what}</p>
              {p.now && <p className="mt-3 break-words font-mono text-[13px]">{p.now}</p>}
              {hist?.configured && !hist.error && (
                <div className="mt-4">
                  <Strip s={series[p.key]} start={start} />
                  <p className="mt-1.5 font-mono text-[12px] text-muted">
                    {series[p.key] && series[p.key].total > 0 ? `${pct(series[p.key].up, series[p.key].total)}% over ${series[p.key].total} checks` : "no samples yet"}
                  </p>
                </div>
              )}
              <p className="mt-3 font-mono text-[12px] text-muted">
                {r.state === "checking" ? "waiting" : r.ms !== undefined ? `${r.ms} ms${r.code ? `, HTTP ${r.code}` : ""}` : "no response"}
              </p>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
