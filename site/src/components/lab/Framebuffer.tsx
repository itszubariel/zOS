"use client";

import { useEffect, useRef, useState, type ReactNode } from "react";
import { whileActive } from "@/components/home/heroUtil";

const SRC = "/screens/desk-hd.png";
const W = 1440;
const H = 810;
const PASSES = [64, 32, 16, 8, 4, 2, 1];
const BASE = { ry: -20, rx: 9, rz: 1.2 };

export function Framebuffer({ children }: { children?: ReactNode }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const tilt = useRef<HTMLDivElement>(null);
  const [pass, setPass] = useState(0);

  useEffect(() => {
    const c = canvas.current!;
    const g = c.getContext("2d")!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const image = new Image();
    image.src = SRC;
    let timer = 0;
    let dead = false;

    const draw = (block: number) => {
      const sw = Math.max(1, Math.ceil(W / block));
      const sh = Math.max(1, Math.ceil(H / block));
      const tiny = document.createElement("canvas");
      tiny.width = sw;
      tiny.height = sh;
      tiny.getContext("2d")!.drawImage(image, 0, 0, sw, sh);
      g.imageSmoothingEnabled = false;
      g.clearRect(0, 0, W, H);
      g.drawImage(tiny, 0, 0, sw, sh, 0, 0, sw * block, sh * block);
    };

    image.onload = () => {
      if (dead) return;
      if (reduce) {
        draw(1);
        setPass(PASSES.length);
        return;
      }
      let i = 0;
      const step = () => {
        if (dead) return;
        draw(PASSES[i]);
        i++;
        setPass(i);
        if (i < PASSES.length) timer = window.setTimeout(step, i < 4 ? 300 : 230);
      };
      timer = window.setTimeout(step, 1100);
    };
    return () => {
      dead = true;
      window.clearTimeout(timer);
    };
  }, []);

  useEffect(() => {
    const el = tilt.current!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const wide = window.matchMedia("(min-width: 1024px)");
    if (reduce || !wide.matches) return;
    let tx = 0;
    let ty = 0;
    let cx = 0;
    let cy = 0;
    let raf = 0;
    const apply = () => {
      el.style.transform = `rotateY(${(BASE.ry + cx * 7).toFixed(2)}deg) rotateX(${(BASE.rx - cy * 6).toFixed(2)}deg) rotateZ(${BASE.rz}deg)`;
    };
    apply();
    const move = (e: PointerEvent) => {
      tx = (e.clientX / window.innerWidth) * 2 - 1;
      ty = (e.clientY / window.innerHeight) * 2 - 1;
    };
    const start = () => {
      const frame = () => {
        raf = requestAnimationFrame(frame);
        const dx = tx - cx;
        const dy = ty - cy;
        if (Math.abs(dx) + Math.abs(dy) < 0.001) return;
        cx += dx * 0.07;
        cy += dy * 0.07;
        apply();
      };
      raf = requestAnimationFrame(frame);
      return () => cancelAnimationFrame(raf);
    };
    window.addEventListener("pointermove", move);
    const un = whileActive(el, start);
    return () => {
      window.removeEventListener("pointermove", move);
      un();
      el.style.transform = "";
    };
  }, []);

  const done = pass >= PASSES.length;

  return (
    <div className="relative [perspective:1800px]">
      <div ref={tilt} className="[transform-style:preserve-3d]">
        <div className="hz-screen [transform-style:preserve-3d]">
          <div className="relative overflow-hidden border-2 border-line-strong bg-black [box-shadow:10px_10px_0_0_color-mix(in_srgb,var(--c-accent)_20%,transparent)]">
            <canvas ref={canvas} width={W} height={H} className="block h-auto w-full" role="img" aria-label="The zOS desktop, decoded in passes" />
            <div className="hz-scan pointer-events-none absolute inset-0" />
            {!done && pass > 0 && (
              <div className="pointer-events-none absolute inset-x-0 h-[3px] bg-accent shadow-[0_0_24px_6px_var(--c-accent)]" style={{ top: `${(pass / PASSES.length) * 100}%` }} />
            )}
            {done && (
              <div className="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden="true">
                <div className="hz-sheen absolute inset-y-0 left-0 w-1/3 -skew-x-12 bg-gradient-to-r from-transparent via-white/15 to-transparent" />
              </div>
            )}
          </div>
          {children}
        </div>
      </div>
      <p className="mt-5 font-mono text-[12px] text-muted lg:mt-8 lg:text-right">
        {done ? "framebuffer 1440x810, decoded" : `decoding pass ${Math.min(pass + 1, PASSES.length)} of ${PASSES.length}, ${PASSES[Math.min(pass, PASSES.length - 1)]}px blocks`}
      </p>
    </div>
  );
}
