"use client";

import { useMemo, useState } from "react";
import { CopyBtn } from "../download/CopyLine";
import "../docs/pages.css";

export type PkgView = { name: string; version: string; kind: string; desc: string; size: number; files: number; depends: string[]; dest: string[] };

const kb = (n: number) => (n < 1024 ? `${n} B` : `${(n / 1024).toFixed(1)} KiB`);

export function PackageBrowser({ packages }: { packages: PkgView[] }) {
  const [q, setQ] = useState("");
  const [kind, setKind] = useState("all");
  const kinds = useMemo(() => ["all", ...Array.from(new Set(packages.map((p) => p.kind)))], [packages]);
  const shown = useMemo(() => {
    const s = q.trim().toLowerCase();
    return packages.filter(
      (p) => (kind === "all" || p.kind === kind) && (!s || p.name.toLowerCase().includes(s) || p.desc.toLowerCase().includes(s) || p.dest.some((d) => d.toLowerCase().includes(s))),
    );
  }, [packages, q, kind]);

  return (
    <div>
      <div className="flex flex-col gap-3 sm:flex-row sm:items-center">
        <label className="relative flex-1">
          <span className="sr-only">Search packages</span>
          <input
            type="search"
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Search by name or description"
            className="h-11 w-full border border-line-strong bg-raised px-4 font-mono text-[14px] text-fg placeholder:text-muted focus:border-accent"
          />
        </label>
        <div className="flex flex-wrap gap-2" role="group" aria-label="Filter by kind">
          {kinds.map((k) => (
            <button
              key={k}
              type="button"
              aria-pressed={kind === k}
              onClick={() => setKind(k)}
              className={`h-11 border px-4 font-mono text-[13px] transition-colors ${
                kind === k ? "border-accent bg-accent text-canvas" : "border-line-strong text-muted hover:text-fg"
              }`}
            >
              {k}
            </button>
          ))}
        </div>
      </div>
      <p className="mt-4 font-mono text-[13px] text-muted" aria-live="polite">
        {shown.length} of {packages.length} packages
      </p>

      {shown.length === 0 ? (
        <p className="zx-panel mt-4 p-6 text-muted">Nothing matches that search.</p>
      ) : (
        <ul className="mt-4 grid gap-4 md:grid-cols-2">
          {shown.map((p) => (
            <li key={p.name} className="zx-panel zx-panel-hover flex flex-col p-5 sm:p-6">
              <div className="flex items-baseline justify-between gap-3">
                <h3 className="font-display text-2xl font-bold tracking-[-0.03em]">{p.name}</h3>
                <span className="font-mono text-[13px] text-muted">v{p.version}</span>
              </div>
              <p className="mt-2 flex-1 text-[15px] leading-relaxed text-muted">{p.desc}</p>
              <div className="mt-4 flex flex-wrap items-center gap-2">
                <span className="zx-chip">{p.kind}</span>
                <span className="zx-chip">{kb(p.size)}</span>
                {p.depends.map((d) => (
                  <span key={d} className="zx-chip">
                    needs {d}
                  </span>
                ))}
              </div>
              <p className="mt-3 break-all font-mono text-[12px] text-muted">{p.dest.join(", ")}</p>
              <div className="zx-code mt-4 flex items-center justify-between gap-3 p-2.5 pl-3">
                <code className="min-w-0 overflow-x-auto whitespace-nowrap">
                  <span className="select-none text-accent">$ </span>pkg install {p.name}
                </code>
                <CopyBtn text={`pkg install ${p.name}`} />
              </div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
