import type { ReactNode } from "react";

const tones = {
  neutral: "text-muted",
  accent: "text-accent",
  ok: "text-ok",
  warn: "text-warn",
  danger: "text-danger",
};

export function Badge({ children, tone = "neutral" }: { children: ReactNode; tone?: keyof typeof tones }) {
  return (
    <span className="pix inline-flex bg-line-strong p-px">
      <span className={`pix inline-flex items-center gap-1.5 bg-raised px-2.5 py-0.5 font-mono text-[12px] font-medium ${tones[tone]}`}>
        {children}
      </span>
    </span>
  );
}
