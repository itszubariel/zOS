"use client";

import { useEffect, useRef, useState } from "react";

const SRC = "/screens/desk-hd.png";
const W = 1440;
const H = 810;
const PASSES = [64, 32, 16, 8, 4, 2, 1];

export function Framebuffer() {
  const canvas = useRef<HTMLCanvasElement>(null);
  const loupe = useRef<HTMLCanvasElement>(null);
  const full = useRef<HTMLCanvasElement | null>(null);
  const img = useRef<HTMLImageElement | null>(null);
  const [pass, setPass] = useState(0);
  const [probe, setProbe] = useState<{ x: number; y: number; rgb: [number, number, number] } | null>(null);

  useEffect(() => {
    const c = canvas.current!;
    const g = c.getContext("2d")!;
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const image = new Image();
    image.src = SRC;
    img.current = image;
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
      const f = document.createElement("canvas");
      f.width = W;
      f.height = H;
      f.getContext("2d", { willReadFrequently: true })!.drawImage(image, 0, 0, W, H);
      full.current = f;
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
        if (i < PASSES.length) timer = window.setTimeout(step, i < 4 ? 260 : 190);
      };
      timer = window.setTimeout(step, 350);
    };
    return () => {
      dead = true;
      window.clearTimeout(timer);
    };
  }, []);

  const move = (e: React.PointerEvent<HTMLDivElement>) => {
    const f = full.current;
    if (!f || pass < PASSES.length) return;
    const r = e.currentTarget.getBoundingClientRect();
    const x = Math.min(W - 1, Math.max(0, Math.floor(((e.clientX - r.left) / r.width) * W)));
    const y = Math.min(H - 1, Math.max(0, Math.floor(((e.clientY - r.top) / r.height) * H)));
    const d = f.getContext("2d")!.getImageData(x, y, 1, 1).data;
    setProbe({ x, y, rgb: [d[0], d[1], d[2]] });
    const l = loupe.current;
    if (l) {
      const lg = l.getContext("2d")!;
      const n = 11;
      lg.imageSmoothingEnabled = false;
      lg.clearRect(0, 0, l.width, l.height);
      lg.drawImage(f, x - 5, y - 5, n, n, 0, 0, l.width, l.height);
      const cell = l.width / n;
      lg.strokeStyle = "rgba(255,255,255,0.18)";
      lg.lineWidth = 1;
      for (let k = 1; k < n; k++) {
        lg.beginPath();
        lg.moveTo(k * cell, 0);
        lg.lineTo(k * cell, l.height);
        lg.moveTo(0, k * cell);
        lg.lineTo(l.width, k * cell);
        lg.stroke();
      }
      lg.strokeStyle = "#fff";
      lg.lineWidth = 2;
      lg.strokeRect(5 * cell, 5 * cell, cell, cell);
    }
    const lo = e.currentTarget.querySelector<HTMLElement>("[data-loupe]");
    if (lo) {
      const px = e.clientX - r.left;
      const py = e.clientY - r.top;
      const flip = px > r.width - 190;
      lo.style.transform = `translate(${flip ? px - 170 : px + 22}px, ${Math.min(py + 22, r.height - 160)}px)`;
    }
  };

  const addr = probe ? (0xfd000000 + (probe.y * W + probe.x) * 4).toString(16).toUpperCase().padStart(8, "0") : "--------";
  const done = pass >= PASSES.length;

  return (
    <div>
      <div
        className="fb group relative overflow-hidden rounded-md border border-line-strong bg-black shadow-window"
        onPointerMove={move}
        onPointerLeave={() => setProbe(null)}
        style={{ cursor: done ? "crosshair" : "progress" }}
      >
        <canvas ref={canvas} width={W} height={H} className="block h-auto w-full" aria-label="Screenshot of the zOS desktop, decoded in passes" role="img" />
        {!done && <div className="fb-beam" style={{ top: `${(pass / PASSES.length) * 100}%` }} />}
        {done && <div className="fb-scan" aria-hidden="true" />}
        <div data-loupe className={`pointer-events-none absolute left-0 top-0 z-10 transition-opacity ${probe ? "opacity-100" : "opacity-0"}`}>
          <div className="overflow-hidden rounded-sm border-2 border-white/80 bg-black shadow-window">
            <canvas ref={loupe} width={132} height={132} className="block size-[132px]" />
          </div>
        </div>
      </div>
      <div className="mt-3 flex flex-wrap items-center justify-between gap-x-6 gap-y-1 font-mono text-[12px] text-muted">
        <span>
          {done ? "framebuffer decoded" : `decoding pass ${Math.min(pass + 1, PASSES.length)}/${PASSES.length}  (${PASSES[Math.min(pass, PASSES.length - 1)]}px blocks)`}
        </span>
        <span className="tabular-nums">
          {probe ? (
            <>
              x={String(probe.x).padStart(4, "0")} y={String(probe.y).padStart(3, "0")} <span className="text-fg">rgb({probe.rgb.join(",")})</span> fb+0x{addr}
              <span className="ml-2 inline-block size-3 translate-y-0.5 rounded-sm border border-line-strong" style={{ background: `rgb(${probe.rgb.join(",")})` }} />
            </>
          ) : (
            done && "hover the screen: pixel inspector"
          )}
        </span>
      </div>
    </div>
  );
}
