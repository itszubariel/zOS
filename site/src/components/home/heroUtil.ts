export type Palette = { accent: string; pink: string; cyan: string; fg: string; line: string; lineStrong: string };

export function readPalette(): Palette {
  const cs = getComputedStyle(document.documentElement);
  const v = (n: string, d: string) => cs.getPropertyValue(n).trim() || d;
  return {
    accent: v("--c-accent", "#cfe3ff"),
    pink: v("--c-pink", "#a9c7f5"),
    cyan: v("--c-cyan", "#7fa8e0"),
    fg: v("--c-fg", "#e8ecf3"),
    line: v("--c-line", "#1d212c"),
    lineStrong: v("--c-line-strong", "#323849"),
  };
}

export function watchTheme(cb: () => void) {
  const mo = new MutationObserver(cb);
  mo.observe(document.documentElement, { attributes: true });
  return () => mo.disconnect();
}

export function hash(n: number) {
  let x = (n + 0x9e3779b9) | 0;
  x = Math.imul(x ^ (x >>> 16), 0x85ebca6b);
  x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35);
  return ((x ^ (x >>> 16)) >>> 0) / 4294967296;
}

export function whileActive(el: Element, run: () => () => void) {
  let stop: (() => void) | null = null;
  let inView = true;
  const sync = () => {
    const want = inView && !document.hidden;
    if (want && !stop) stop = run();
    else if (!want && stop) {
      stop();
      stop = null;
    }
  };
  const io = new IntersectionObserver(([e]) => {
    inView = e.isIntersecting;
    sync();
  });
  io.observe(el);
  document.addEventListener("visibilitychange", sync);
  sync();
  return () => {
    io.disconnect();
    document.removeEventListener("visibilitychange", sync);
    if (stop) stop();
  };
}
