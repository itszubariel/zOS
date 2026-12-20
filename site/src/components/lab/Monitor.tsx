"use client";

import type { ReactNode } from "react";
import { useInView } from "@/lib/hooks";

export function Monitor({ children }: { children: ReactNode }) {
  const [ref, seen] = useInView<HTMLDivElement>(0.25);
  return (
    <div ref={ref}>
      <div className="relative rounded-[18px] border-2 border-line-strong bg-surface p-3 shadow-window sm:p-5">
        <div className={`crt overflow-hidden rounded-md ${seen ? "on" : ""}`}>{children}</div>
        <div className="mt-3 flex items-center justify-between px-1 font-mono text-[10px] uppercase text-muted sm:mt-4">
          <span>zOS monitor</span>
          <span className="flex items-center gap-2">
            {seen ? "power" : "standby"}
            <span className={`relative size-2 rounded-full transition-colors duration-500 ${seen ? "bg-ok" : "bg-warn"}`}>
              {seen && <span className="ping absolute inset-0 rounded-full bg-ok" />}
            </span>
          </span>
        </div>
      </div>
      <div className="mx-auto h-8 w-24 border-x-2 border-line-strong bg-raised sm:h-10 sm:w-32" />
      <div className="mx-auto h-2.5 w-52 rounded-sm border-2 border-line-strong bg-surface sm:w-72" />
    </div>
  );
}
