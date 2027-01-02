import type { ReactNode } from "react";

export function UtilHeader({ title, lead, children }: { title: string; lead?: ReactNode; children?: ReactNode }) {
  return (
    <header className="border-b border-line">
      <div className="mx-auto w-full max-w-[1240px] px-5 pb-12 pt-28 sm:px-8 md:pb-16 md:pt-36">
        <h1 className="font-display text-[44px] font-bold leading-[0.98] tracking-[-0.035em] sm:text-[64px] md:text-[96px]">{title}</h1>
        {lead && <p className="mt-6 max-w-[62ch] text-[17px] leading-[1.6] text-muted md:text-[19px]">{lead}</p>}
        {children && <div className="mt-8">{children}</div>}
      </div>
    </header>
  );
}
