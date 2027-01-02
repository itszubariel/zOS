import type { ReactNode } from "react";
import { Scramble } from "./Scramble";
import "./docs/pages.css";

export function PageHero({
  eyebrow,
  title,
  lead,
  children,
  addr,
  aside,
}: {
  eyebrow?: string;
  title: string;
  lead?: ReactNode;
  children?: ReactNode;
  addr?: string;
  aside?: ReactNode;
}) {
  return (
    <section className="relative overflow-hidden border-b border-line">
      <div className="zx-grid pointer-events-none absolute inset-0" aria-hidden="true" />
      <div className="relative mx-auto w-full max-w-[1240px] px-5 pb-12 pt-14 sm:px-8 md:pb-16 md:pt-24">
        {(eyebrow || addr) && (
          <p className="rise mb-6 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[13px] text-muted">
            <span className="inline-block size-2 bg-accent" aria-hidden="true" />
            {addr && <span className="text-accent">{addr}</span>}
            {eyebrow && <span>{eyebrow}</span>}
          </p>
        )}
        <div className={aside ? "grid gap-10 lg:grid-cols-12 lg:items-end" : ""}>
          <div className={aside ? "lg:col-span-7" : ""}>
            <h1 className="font-display max-w-4xl text-[clamp(2.5rem,7vw,5.25rem)] font-extrabold leading-[0.98] tracking-[-0.035em]">
              <Scramble text={title} />
            </h1>
            {lead && (
              <p className="rise mt-6 max-w-[60ch] text-[17px] leading-relaxed text-muted md:text-lg" style={{ animationDelay: "0.2s" }}>
                {lead}
              </p>
            )}
          </div>
          {aside && (
            <div className="rise lg:col-span-5" style={{ animationDelay: "0.3s" }}>
              {aside}
            </div>
          )}
        </div>
        {children && (
          <div className="rise mt-9" style={{ animationDelay: "0.35s" }}>
            {children}
          </div>
        )}
      </div>
    </section>
  );
}
