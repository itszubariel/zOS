"use client";

import { useEffect, useRef, useState } from "react";

const COLS = 22;
const ROWS = 14;
const CELL = 20;

type P = { x: number; y: number };

export function Snake({ active }: { active: boolean }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const state = useRef({ snake: [{ x: 6, y: 7 }] as P[], dir: { x: 1, y: 0 }, next: { x: 1, y: 0 }, food: { x: 15, y: 7 }, alive: true, started: false, score: 0 });
  const [score, setScore] = useState(0);
  const [best, setBest] = useState(0);
  const [msg, setMsg] = useState("Arrow keys or WASD to start");
  const activeRef = useRef(active);

  useEffect(() => {
    activeRef.current = active;
  }, [active]);

  useEffect(() => {
    const el = canvas.current;
    const ctx = el?.getContext("2d");
    if (!el || !ctx) return;
    const css = getComputedStyle(el);
    const col = (n: string) => css.getPropertyValue(n).trim();

    const reset = () => {
      const s = state.current;
      s.snake = [{ x: 6, y: 7 }];
      s.dir = { x: 1, y: 0 };
      s.next = { x: 1, y: 0 };
      s.alive = true;
      s.started = false;
      s.score = 0;
      s.food = { x: 15, y: 7 };
      setScore(0);
      setMsg("Arrow keys or WASD to start");
    };

    const draw = () => {
      const s = state.current;
      ctx.fillStyle = col("--os-win2");
      ctx.fillRect(0, 0, el.width, el.height);
      ctx.fillStyle = col("--os-line");
      for (let x = 0; x < COLS; x++) for (let y = 0; y < ROWS; y++) ctx.fillRect(x * CELL + 9, y * CELL + 9, 2, 2);
      ctx.fillStyle = col("--os-bad");
      ctx.beginPath();
      ctx.arc(s.food.x * CELL + CELL / 2, s.food.y * CELL + CELL / 2, CELL / 2 - 3, 0, 7);
      ctx.fill();
      s.snake.forEach((p, i) => {
        ctx.fillStyle = i === 0 ? col("--os-fg") : col("--os-acc");
        ctx.globalAlpha = Math.max(0.4, 1 - i * 0.03);
        ctx.fillRect(p.x * CELL + 1, p.y * CELL + 1, CELL - 2, CELL - 2);
      });
      ctx.globalAlpha = 1;
    };

    const tick = () => {
      const s = state.current;
      if (!s.started || !s.alive) return draw();
      s.dir = s.next;
      const head = { x: s.snake[0].x + s.dir.x, y: s.snake[0].y + s.dir.y };
      const hit = head.x < 0 || head.y < 0 || head.x >= COLS || head.y >= ROWS || s.snake.some((p) => p.x === head.x && p.y === head.y);
      if (hit) {
        s.alive = false;
        setBest((b) => Math.max(b, s.score));
        setMsg("Game over. Press any arrow key to restart");
        return draw();
      }
      s.snake.unshift(head);
      if (head.x === s.food.x && head.y === s.food.y) {
        s.score++;
        setScore(s.score);
        do {
          s.food = { x: Math.floor(Math.random() * COLS), y: Math.floor(Math.random() * ROWS) };
        } while (s.snake.some((p) => p.x === s.food.x && p.y === s.food.y));
      } else s.snake.pop();
      draw();
    };

    const steer = (dx: number, dy: number) => {
      const s = state.current;
      if (!s.alive) reset();
      if (s.dir.x === -dx && s.dir.y === -dy && s.snake.length > 1) return;
      s.next = { x: dx, y: dy };
      if (!s.started) {
        s.started = true;
        setMsg("Eat the red dots");
      }
    };

    const onKey = (e: KeyboardEvent) => {
      if (!activeRef.current) return;
      const map: Record<string, [number, number]> = {
        ArrowUp: [0, -1], w: [0, -1], ArrowDown: [0, 1], s: [0, 1], ArrowLeft: [-1, 0], a: [-1, 0], ArrowRight: [1, 0], d: [1, 0],
      };
      const m = map[e.key];
      if (!m) return;
      e.preventDefault();
      steer(m[0], m[1]);
    };

    let sx = 0;
    let sy = 0;
    const down = (e: PointerEvent) => {
      sx = e.clientX;
      sy = e.clientY;
    };
    const up = (e: PointerEvent) => {
      const dx = e.clientX - sx;
      const dy = e.clientY - sy;
      if (Math.max(Math.abs(dx), Math.abs(dy)) < 24) return;
      if (Math.abs(dx) > Math.abs(dy)) steer(Math.sign(dx), 0);
      else steer(0, Math.sign(dy));
    };

    draw();
    const id = window.setInterval(tick, 115);
    window.addEventListener("keydown", onKey);
    el.addEventListener("pointerdown", down);
    el.addEventListener("pointerup", up);
    return () => {
      window.clearInterval(id);
      window.removeEventListener("keydown", onKey);
      el.removeEventListener("pointerdown", down);
      el.removeEventListener("pointerup", up);
    };
  }, []);

  return (
    <div className="flex h-full flex-col bg-[color:var(--os-win)] text-[color:var(--os-fg)]">
      <div className="flex items-center justify-between px-3.5 py-2 font-mono text-[12px] text-[color:var(--os-dim)]">
        <span>score {score}</span>
        <span className="truncate px-2">{msg}</span>
        <span>best {best}</span>
      </div>
      <div className="grid min-h-0 flex-1 place-items-center px-3 pb-3">
        <canvas
          ref={canvas}
          width={COLS * CELL}
          height={ROWS * CELL}
          className="max-h-full w-full max-w-[440px] touch-none rounded-sm border border-[color:var(--os-line)]"
          style={{ aspectRatio: `${COLS} / ${ROWS}` }}
        />
      </div>
    </div>
  );
}
