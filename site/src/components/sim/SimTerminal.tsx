"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { useInView } from "@/lib/hooks";
import { commandNames, execute, type Ctx, type SimData, type Tone } from "./commands";
import type { SimFs } from "./fs";

type Line = { text: string; tone: Tone; id: number };

const toneClass: Record<Tone, string> = {
  fg: "text-[color:var(--os-fg)]",
  dim: "text-[color:var(--os-dim)]",
  ok: "text-[color:var(--os-ok)]",
  bad: "text-[color:var(--os-bad)]",
  acc: "text-[color:var(--os-acc)]",
};

export function SimTerminal({
  fs,
  data,
  installed,
  active,
  os,
  setOs,
  open,
  close,
}: {
  fs: SimFs;
  data: SimData;
  installed: Map<string, string>;
  active: boolean;
  os: "dark" | "light";
  setOs: (t: "dark" | "light") => void;
  open: (a: "notes" | "snake" | "terminal") => void;
  close: () => void;
}) {
  const [lines, setLines] = useState<Line[]>([]);
  const [input, setInput] = useState("");
  const [cwd, setCwdState] = useState("/home/guest");
  const [prompt, setPrompt] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const idRef = useRef(0);
  const cwdRef = useRef("/home/guest");
  const cancel = useRef(0);
  const history = useRef<string[]>([]);
  const hpos = useRef(-1);
  const asker = useRef<((l: string) => string | null) | null>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const [started] = useState(() => Date.now());
  const typed = useRef(false);
  const osRef = useRef(os);
  const [boxRef, seen] = useInView<HTMLDivElement>(0.35);
  const runRef = useRef<(l: string) => Promise<void>>(async () => {});

  useEffect(() => {
    osRef.current = os;
  }, [os]);

  const push = useCallback((text: string, tone: Tone = "fg") => {
    setLines((l) => [...l.slice(-400), { text, tone, id: idRef.current++ }]);
  }, []);

  const makeCtx = useCallback(
    (token: number): Ctx => ({
      out: push,
      sleep: (ms) => new Promise((r) => setTimeout(r, ms)),
      cancelled: () => cancel.current !== token,
      fs,
      cwd: () => cwdRef.current,
      setCwd: (p) => {
        cwdRef.current = p;
        setCwdState(p);
      },
      data,
      installed,
      clear: () => setLines([]),
      open,
      closeSelf: close,
      setOs,
      os: () => osRef.current,
      ask: (p, h) => {
        asker.current = h;
        setPrompt(p);
      },
      history: () => history.current,
      uptime: () => Math.floor((Date.now() - started) / 1000),
    }),
    [push, fs, data, installed, open, close, setOs, started],
  );

  const run = useCallback(
    async (line: string) => {
      const shown = cwdRef.current === "/home/guest" ? "~" : cwdRef.current;
      if (asker.current) {
        push(`${prompt ?? ""}${line}`, "dim");
        const next = asker.current(line);
        if (next === null) {
          asker.current = null;
          setPrompt(null);
        } else setPrompt(next);
        return;
      }
      push(`guest@zos ${shown} > ${line}`, "acc");
      if (line.trim()) {
        history.current.push(line);
        hpos.current = -1;
      }
      const token = ++cancel.current;
      setBusy(true);
      try {
        await execute(makeCtx(token), line);
      } finally {
        if (cancel.current === token) setBusy(false);
      }
    },
    [makeCtx, prompt, push],
  );

  useEffect(() => {
    runRef.current = run;
  }, [run]);

  useEffect(() => {
    scroller.current?.scrollTo({ top: scroller.current.scrollHeight });
  }, [lines, prompt]);

  useEffect(() => {
    if (!seen || typed.current) return;
    typed.current = true;
    push(`zOS ${data.version}  -  type help for commands`, "dim");
    push("A small simulation in your browser. The real thing boots in QEMU.", "dim");
    push("");
    let i = 0;
    const word = "zfetch";
    const id = window.setInterval(() => {
      i++;
      setInput(word.slice(0, i));
      if (i >= word.length) {
        window.clearInterval(id);
        window.setTimeout(() => {
          setInput("");
          void runRef.current(word);
        }, 350);
      }
    }, 110);
    return () => window.clearInterval(id);
  }, [seen, data.version, push]);

  useEffect(() => {
    if (active) field.current?.focus({ preventScroll: true });
  }, [active]);

  const onKey = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      if (busy && !asker.current) return;
      const v = input;
      setInput("");
      void run(v);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      const h = history.current;
      if (!h.length) return;
      hpos.current = hpos.current < 0 ? h.length - 1 : Math.max(0, hpos.current - 1);
      setInput(h[hpos.current]);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      const h = history.current;
      if (hpos.current < 0) return;
      hpos.current++;
      if (hpos.current >= h.length) {
        hpos.current = -1;
        setInput("");
      } else setInput(h[hpos.current]);
    } else if (e.key === "Tab") {
      e.preventDefault();
      const parts = input.split(/\s+/);
      const last = parts[parts.length - 1];
      const pool = parts.length === 1 ? commandNames : fs.list(cwdRef.current).map((f) => f.name);
      const m = pool.filter((n) => n.startsWith(last));
      if (m.length === 1) setInput([...parts.slice(0, -1), m[0]].join(" ") + " ");
      else if (m.length > 1) push(m.join("   "), "dim");
    } else if (e.ctrlKey && e.key.toLowerCase() === "c") {
      e.preventDefault();
      cancel.current++;
      asker.current = null;
      setPrompt(null);
      setBusy(false);
      push("^C", "dim");
      setInput("");
    } else if (e.ctrlKey && e.key.toLowerCase() === "l") {
      e.preventDefault();
      setLines([]);
    }
  };

  const shown = cwd === "/home/guest" ? "~" : cwd;
  return (
    <div
      ref={boxRef}
      className="flex h-full min-h-0 flex-col bg-[color:var(--os-win)] font-mono text-[12.5px] leading-[1.55] sm:text-[13px]"
      onClick={() => field.current?.focus({ preventScroll: true })}
    >
      <div ref={scroller} className="min-h-0 flex-1 overflow-y-auto px-3.5 py-3">
        {lines.map((l) => (
          <div key={l.id} className={`whitespace-pre-wrap break-words ${toneClass[l.tone]}`}>
            {l.text || "\u00a0"}
          </div>
        ))}
        {
          <label className={busy ? "sr-only" : "flex items-center whitespace-pre text-[color:var(--os-fg)]"}>
            {prompt !== null ? (
              <span className="text-[color:var(--os-dim)]">{prompt}</span>
            ) : (
              <>
                <span className="text-[color:var(--os-acc)]">guest@zos</span>
                <span className="text-[color:var(--os-dim)]">{` ${shown} > `}</span>
              </>
            )}
            <input
              ref={field}
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={onKey}
              onPointerDown={() => (typed.current = true)}
              className="min-w-0 flex-1 bg-transparent text-[color:var(--os-fg)] caret-[color:var(--os-acc)] outline-none"
              autoCapitalize="off"
              autoCorrect="off"
              spellCheck={false}
              aria-label="Terminal input"
            />
          </label>
        }
        {busy && <div className="text-[color:var(--os-dim)]">running... (Ctrl+C stops)</div>}
      </div>
    </div>
  );
}
