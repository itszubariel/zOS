"use client";

import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { Logo } from "../Logo";
import { Snake } from "./Snake";
import { SimTerminal } from "./SimTerminal";
import { SimFs } from "./fs";
import type { SimData } from "./commands";

type AppId = "terminal" | "notes" | "snake";

type Win = { id: AppId; title: string; fx: number; fy: number; fw: number; fh: number; open: boolean; min: boolean; max: boolean; z: number };

const initial: Win[] = [
  { id: "terminal", title: "Terminal - /home/guest", fx: 0.03, fy: 0.05, fw: 0.6, fh: 0.74, open: true, min: false, max: false, z: 2 },
  { id: "notes", title: "welcome.txt", fx: 0.5, fy: 0.15, fw: 0.46, fh: 0.54, open: true, min: false, max: false, z: 1 },
  { id: "snake", title: "Snake", fx: 0.3, fy: 0.1, fw: 0.42, fh: 0.7, open: false, min: false, max: false, z: 0 },
];

const PANEL = 40;
const NOTES_PATH = "/home/guest/welcome.txt";

function Clock() {
  const t = useSyncExternalStore(
    (cb) => {
      const id = window.setInterval(cb, 15000);
      return () => window.clearInterval(id);
    },
    () => Math.floor(Date.now() / 15000),
    () => 0,
  );
  const d = new Date(t * 15000);
  return <span className="tabular-nums">{t ? d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : "--:--"}</span>;
}

function Icon({ id }: { id: AppId }) {
  const p = { width: 15, height: 15, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: 2, strokeLinecap: "round" as const, strokeLinejoin: "round" as const };
  if (id === "terminal") return <svg {...p}><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M7 9l3 3-3 3M12 15h5" /></svg>;
  if (id === "notes") return <svg {...p}><path d="M6 3h9l4 4v14H6z" /><path d="M9 11h7M9 15h7" /></svg>;
  return <svg {...p}><path d="M4 18V8h6v4h6v6z" /><circle cx="19" cy="6" r="1.5" /></svg>;
}

export function MiniDesktop({ data }: { data: SimData }) {
  const box = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  const [wins, setWins] = useState<Win[]>(initial);
  const [focus, setFocus] = useState<AppId>("terminal");
  const [os, setOs] = useState<"dark" | "light">("dark");
  const [rev, setRev] = useState(0);
  const [fs] = useState(() => {
    const f = new SimFs();
    f.onChange = () => setRev((r) => r + 1);
    return f;
  });
  const zTop = useRef(3);
  const installed = useMemo(() => new Map<string, string>(), []);

  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setSize({ w: el.clientWidth, h: el.clientHeight }));
    ro.observe(el);
    setSize({ w: el.clientWidth, h: el.clientHeight });
    return () => ro.disconnect();
  }, []);

  const small = size.w > 0 && size.w < 640;
  const area = size.h - PANEL;

  const raise = useCallback((id: AppId) => {
    setFocus(id);
    setWins((ws) => ws.map((w) => (w.id === id ? { ...w, z: ++zTop.current, min: false } : w)));
  }, []);

  const openApp = useCallback(
    (id: AppId) => {
      setWins((ws) => ws.map((w) => (w.id === id ? { ...w, open: true, min: false, z: ++zTop.current } : w)));
      setFocus(id);
    },
    [],
  );

  const closeApp = useCallback((id: AppId) => {
    setWins((ws) => ws.map((w) => (w.id === id ? { ...w, open: false } : w)));
  }, []);

  const patch = (id: AppId, p: Partial<Win>) => setWins((ws) => ws.map((w) => (w.id === id ? { ...w, ...p } : w)));

  const drag = (e: React.PointerEvent, w: Win) => {
    if (small || w.max || (e.target as HTMLElement).closest("button")) return;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const sx = e.clientX;
    const sy = e.clientY;
    const ox = w.fx;
    const oy = w.fy;
    const move = (ev: PointerEvent) => {
      const fx = Math.min(1 - w.fw, Math.max(0, ox + (ev.clientX - sx) / size.w));
      const fy = Math.min((area - 36) / size.h, Math.max(0, oy + (ev.clientY - sy) / size.h));
      patch(w.id, { fx, fy });
    };
    const up = () => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
  };

  const rect = (w: Win): React.CSSProperties => {
    if (small || w.max) return { left: 0, top: 0, width: "100%", height: area };
    return { left: w.fx * size.w, top: w.fy * size.h, width: w.fw * size.w, height: w.fh * size.h };
  };

  const notes = fs.read(NOTES_PATH) ?? "";
  void rev;

  return (
    <div>
      <div
        ref={box}
        data-os={os}
        className="os-scope relative h-[560px] select-none overflow-hidden rounded-lg border border-line bg-[color:var(--os-bg)] shadow-window"
        style={{ backgroundImage: "radial-gradient(circle at 50% 120%, color-mix(in srgb, var(--os-acc) 14%, transparent), transparent 60%)" }}
      >
        {size.w > 0 &&
          wins.map((w) => {
            const visible = w.open && !w.min && (!small || focus === w.id);
            if (!w.open) return null;
            const focused = focus === w.id;
            return (
              <section
                key={w.id}
                aria-label={w.title}
                onPointerDown={() => raise(w.id)}
                className={`absolute flex flex-col overflow-hidden rounded-md border bg-[color:var(--os-win)] shadow-[0_20px_50px_-20px_rgb(0_0_0/0.8)] transition-[opacity,transform] duration-200 ${
                  focused ? "border-[color:var(--os-acc)]" : "border-[color:var(--os-line)]"
                } ${visible ? "opacity-100" : "pointer-events-none scale-95 opacity-0"}`}
                style={{ ...rect(w), zIndex: w.z }}
              >
                <header
                  onPointerDown={(e) => drag(e, w)}
                  onDoubleClick={() => !small && patch(w.id, { max: !w.max })}
                  className={`flex h-8 shrink-0 items-center justify-between border-b border-[color:var(--os-line)] bg-[color:var(--os-win2)] px-3 text-[12px] text-[color:var(--os-dim)] ${small ? "" : "cursor-grab active:cursor-grabbing"}`}
                >
                  <span className="flex items-center gap-2 text-[color:var(--os-fg)]">
                    <Icon id={w.id} />
                    <span className="truncate">{w.id === "notes" ? `Notes - ${w.title}` : w.title}</span>
                  </span>
                  <span className="flex items-center gap-1">
                    <button type="button" aria-label="Minimize" onClick={() => patch(w.id, { min: true })} className="grid size-5 place-items-center rounded-sm hover:bg-[color:var(--os-line)]">
                      <svg width="10" height="10" viewBox="0 0 10 10"><path d="M1 8h8" stroke="currentColor" strokeWidth="1.4" /></svg>
                    </button>
                    {!small && (
                      <button type="button" aria-label="Maximize" onClick={() => patch(w.id, { max: !w.max })} className="grid size-5 place-items-center rounded-sm hover:bg-[color:var(--os-line)]">
                        <svg width="10" height="10" viewBox="0 0 10 10" fill="none"><rect x="1.5" y="1.5" width="7" height="7" stroke="currentColor" strokeWidth="1.4" /></svg>
                      </button>
                    )}
                    <button type="button" aria-label="Close" onClick={() => closeApp(w.id)} className="grid size-5 place-items-center rounded-sm hover:bg-[color:var(--os-bad)] hover:text-white">
                      <svg width="10" height="10" viewBox="0 0 10 10"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" strokeWidth="1.4" /></svg>
                    </button>
                  </span>
                </header>
                <div className="min-h-0 flex-1 select-text">
                  {w.id === "terminal" && (
                    <SimTerminal
                      fs={fs}
                      data={data}
                      installed={installed}
                      active={focused && visible}
                      os={os}
                      setOs={setOs}
                      open={(a) => openApp(a)}
                      close={() => closeApp("terminal")}
                    />
                  )}
                  {w.id === "notes" && (
                    <textarea
                      value={notes}
                      onChange={(e) => fs.write(NOTES_PATH, e.target.value)}
                      spellCheck={false}
                      aria-label="Notes"
                      className="size-full resize-none bg-[color:var(--os-win)] p-3.5 font-mono text-[12.5px] leading-[1.7] text-[color:var(--os-fg)] outline-none sm:text-[13px]"
                    />
                  )}
                  {w.id === "snake" && <Snake active={focused && visible} />}
                </div>
              </section>
            );
          })}

        <div className="absolute inset-x-0 bottom-0 z-[999] flex h-10 items-center justify-between border-t border-[color:var(--os-line)] bg-[color:var(--os-win)] px-2 text-[12px] text-[color:var(--os-dim)]">
          <div className="flex items-center gap-1">
            <span className="mr-1 grid size-7 place-items-center">
              <Logo size={20} />
            </span>
            {wins.map((w) => (
              <button
                key={w.id}
                type="button"
                onClick={() => (w.open && !w.min && focus === w.id ? patch(w.id, { min: true }) : openApp(w.id))}
                className={`relative flex h-7 items-center gap-1.5 rounded-sm px-2.5 transition-colors hover:bg-[color:var(--os-line)] ${w.open && !w.min && focus === w.id ? "bg-[color:var(--os-win2)] text-[color:var(--os-fg)]" : ""}`}
                aria-label={`${w.id}${w.open ? "" : " (closed)"}`}
              >
                <Icon id={w.id} />
                <span className="hidden capitalize sm:inline">{w.id}</span>
                {w.open && <span className="absolute inset-x-2 bottom-0 h-[2px] rounded-full bg-[color:var(--os-acc)]" />}
              </button>
            ))}
          </div>
          <div className="flex items-center gap-3 pr-1">
            <button type="button" onClick={() => setOs(os === "dark" ? "light" : "dark")} aria-label="Switch the simulated desktop theme" className="rounded-sm px-1.5 py-1 hover:bg-[color:var(--os-line)]">
              {os === "dark" ? "dark" : "light"}
            </button>
            <span className="hidden sm:inline">CPU 4 cores</span>
            <Clock />
          </div>
        </div>
      </div>
      <p className="mt-4 text-[13px] text-muted">
        A simulation in your browser, using the real command output. Drag windows by their title bars, edit the Notes file and{" "}
        <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[12px] text-fg">cat</code> it in the terminal, try{" "}
        <code className="rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[12px] text-fg">pkg install mandel</code>, or open Snake from the panel.
      </p>
    </div>
  );
}
