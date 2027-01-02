"use client";

import { useSyncExternalStore } from "react";
import { getTheme, setTheme, subscribeTheme } from "@/lib/theme";

export function ThemeToggle() {
  const theme = useSyncExternalStore(subscribeTheme, getTheme, () => "dark" as const);
  return (
    <button
      type="button"
      onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
      className="group grid size-10 place-items-center text-muted transition-colors hover:text-fg"
      aria-label={theme === "dark" ? "Switch to light theme" : "Switch to dark theme"}
    >
      <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor" shapeRendering="crispEdges" aria-hidden="true" className="transition-transform duration-200 group-active:scale-90">
        {theme === "dark" ? (
          <path d="M9 1h2v3H9zM9 16h2v3H9zM1 9h3v2H1zM16 9h3v2h-3zM3 3h2v2H3zM15 3h2v2h-2zM3 15h2v2H3zM15 15h2v2h-2zM7 6h6v1h1v6h-1v1H7v-1H6V7h1z" />
        ) : (
          <path d="M8 2h5v2h-2v1H9v2H8v6h1v2h2v1h2v2H8v-1H6v-1H5v-2H4V6h1V4h1V3h2z" />
        )}
      </svg>
    </button>
  );
}
