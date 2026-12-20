import type { ReactNode } from "react";
import { Scramble } from "./Scramble";
import { PixelField } from "./lab/PixelField";

export function PageHero({ eyebrow, title, lead, children }: { eyebrow: string; title: string; lead?: ReactNode; children?: ReactNode }) {
  return (
    <section className="relative overflow-hidden border-b border-line">
      <PixelField />
      <div className="relative mx-auto w-full max-w-6xl px-5 py-14 sm:px-8 md:py-20">
        <p className="eyebrow-bar rise mb-3 font-mono text-label font-medium text-accent">{eyebrow}</p>
        <h1 className="max-w-3xl text-[34px] font-semibold leading-[1.05] tracking-[-0.03em] md:text-[56px]">
          <Scramble text={title} />
        </h1>
        {lead && (
          <p className="rise mt-5 max-w-2xl text-lg leading-relaxed text-muted md:text-xl" style={{ animationDelay: "0.25s" }}>
            {lead}
          </p>
        )}
        {children && (
          <div className="rise mt-7" style={{ animationDelay: "0.4s" }}>
            {children}
          </div>
        )}
      </div>
    </section>
  );
}
