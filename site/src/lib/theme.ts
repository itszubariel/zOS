const listeners = new Set<() => void>();

export type Theme = "dark" | "light";

export function subscribeTheme(cb: () => void) {
  listeners.add(cb);
  return () => {
    listeners.delete(cb);
  };
}

export function getTheme(): Theme {
  return document.documentElement.dataset.theme === "light" ? "light" : "dark";
}

export function setTheme(t: Theme) {
  document.documentElement.dataset.theme = t;
  try {
    localStorage.setItem("zos-theme", t);
  } catch {}
  listeners.forEach((l) => l());
}
