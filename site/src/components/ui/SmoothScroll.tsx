"use client";

import { useEffect } from "react";

function scrollableAncestor(el: EventTarget | null, dy: number) {
  let n = el instanceof Element ? el : null;
  while (n && n !== document.body && n !== document.documentElement) {
    const s = getComputedStyle(n);
    const oy = s.overflowY;
    if ((oy === "auto" || oy === "scroll") && n.scrollHeight > n.clientHeight + 1) {
      const atTop = n.scrollTop <= 0;
      const atBottom = n.scrollTop + n.clientHeight >= n.scrollHeight - 1;
      if ((dy < 0 && !atTop) || (dy > 0 && !atBottom)) return true;
    }
    n = n.parentElement;
  }
  return false;
}

function stopList() {
  const out: number[] = [];
  document.querySelectorAll<HTMLElement>("[data-stops]").forEach((el) => {
    const top = el.getBoundingClientRect().top + window.scrollY;
    const span = el.offsetHeight - window.innerHeight;
    el.dataset.stops!.split(",").forEach((f) => out.push(Math.round(top + parseFloat(f) * span)));
  });
  return out.sort((a, b) => a - b);
}

export function SmoothScroll() {
  useEffect(() => {
    const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const fine = matchMedia("(hover: hover) and (pointer: fine)").matches;
    const smooth = !reduce && fine;

    const root = document.documentElement;
    const prev = root.style.scrollBehavior;
    if (smooth) root.style.scrollBehavior = "auto";

    let target = window.scrollY;
    let current = window.scrollY;
    let raf = 0;
    let running = false;

    const limit = () => Math.max(0, root.scrollHeight - window.innerHeight);
    const clamp = (v: number) => Math.max(0, Math.min(limit(), v));

    const tick = () => {
      const d = target - current;
      if (Math.abs(d) < 0.4) {
        current = target;
        window.scrollTo(0, current);
        running = false;
        return;
      }
      current += d * 0.1;
      window.scrollTo(0, current);
      raf = requestAnimationFrame(tick);
    };

    const go = () => {
      if (!running) {
        running = true;
        raf = requestAnimationFrame(tick);
      }
    };

    let lastWheel = 0;
    let locked = false;
    let lockUntil = 0;
    let lockDir = 0;

    const onWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.defaultPrevented || e.deltaY === 0 || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
      if (scrollableAncestor(e.target, e.deltaY)) return;
      e.preventDefault();
      const now = performance.now();
      const gap = now - lastWheel;
      lastWheel = now;
      const dir = Math.sign(e.deltaY);
      if (locked) {
        if (dir !== lockDir || (gap > 90 && now > lockUntil)) locked = false;
        else return;
      }
      if (!running) {
        current = window.scrollY;
        target = current;
      }
      const unit = e.deltaMode === 1 ? 34 : e.deltaMode === 2 ? window.innerHeight : 1;
      let next = clamp(target + e.deltaY * unit);
      const stops = stopList();
      if (dir > 0) {
        const s = stops.find((v) => v > current + 2);
        if (s !== undefined && next >= s) {
          next = s;
          locked = true;
        }
      } else {
        let s: number | undefined;
        for (const v of stops) if (v < current - 2) s = v;
        if (s !== undefined && next <= s) {
          next = s;
          locked = true;
        }
      }
      if (locked) {
        lockDir = dir;
        lockUntil = now + 380;
      }
      target = next;
      go();
    };

    const onScroll = () => {
      if (!running) {
        current = window.scrollY;
        target = current;
      }
    };

    const onClick = (e: MouseEvent) => {
      if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
      const a = (e.target as Element | null)?.closest?.("a[href^='#']:not([data-native])") as HTMLAnchorElement | null;
      if (!a) return;
      const id = decodeURIComponent(a.getAttribute("href")!.slice(1));
      if (!id) return;
      const el = document.getElementById(id);
      if (!el) return;
      e.preventDefault();
      const top = el.getBoundingClientRect().top + window.scrollY - 72;
      if (!smooth) {
        window.scrollTo({ top: Math.max(0, top), behavior: reduce ? "auto" : "smooth" });
        return;
      }
      current = window.scrollY;
      target = clamp(top);
      locked = false;
      go();
    };

    const onResize = () => {
      target = clamp(target);
    };

    if (smooth) {
      window.addEventListener("wheel", onWheel, { passive: false });
      window.addEventListener("scroll", onScroll, { passive: true });
      window.addEventListener("resize", onResize);
    }
    document.addEventListener("click", onClick);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("wheel", onWheel);
      window.removeEventListener("scroll", onScroll);
      window.removeEventListener("resize", onResize);
      document.removeEventListener("click", onClick);
      root.style.scrollBehavior = prev;
    };
  }, []);

  return null;
}
