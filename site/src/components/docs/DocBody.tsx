"use client";

import { useEffect, useRef, type ReactNode } from "react";
import "./pages.css";

export function DocBody({ children, className = "" }: { children: ReactNode; className?: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const bar = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const root = ref.current;
    if (!root) return;
    const timers: number[] = [];
    root.querySelectorAll<HTMLPreElement>("pre").forEach((pre) => {
      if (pre.parentElement?.classList.contains("zx-pre")) return;
      const wrap = document.createElement("div");
      wrap.className = "zx-pre";
      pre.parentNode?.insertBefore(wrap, pre);
      const head = document.createElement("div");
      head.className = "zx-pre-bar";
      const lang = pre.querySelector("code")?.className.match(/language-(\w+)/)?.[1] ?? "";
      const label = document.createElement("span");
      label.textContent = lang;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "zx-copy";
      btn.textContent = "Copy";
      btn.setAttribute("aria-label", "Copy code");
      btn.addEventListener("click", async () => {
        const text = pre.innerText.replace(/\n$/, "");
        try {
          await navigator.clipboard.writeText(text);
        } catch {
          return;
        }
        btn.textContent = "Copied";
        btn.dataset.done = "true";
        timers.push(
          window.setTimeout(() => {
            btn.textContent = "Copy";
            btn.dataset.done = "false";
          }, 1600),
        );
      });
      head.append(label, btn);
      wrap.append(head, pre);
    });
    return () => timers.forEach((t) => clearTimeout(t));
  }, []);

  useEffect(() => {
    const el = bar.current;
    const root = ref.current;
    if (!el || !root) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const r = root.getBoundingClientRect();
      const total = r.height - window.innerHeight * 0.6;
      const p = total > 0 ? Math.min(1, Math.max(0, -r.top / total)) : 0;
      el.style.transform = `scaleX(${p})`;
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", on, { passive: true });
    window.addEventListener("resize", on);
    return () => {
      window.removeEventListener("scroll", on);
      window.removeEventListener("resize", on);
      cancelAnimationFrame(raf);
    };
  }, []);

  return (
    <>
      <div ref={bar} className="zx-progress" aria-hidden="true" />
      <div ref={ref} className={className}>
        {children}
      </div>
    </>
  );
}
