import type { ReactNode } from "react";

export function Window({
  title,
  children,
  className = "",
}: {
  title: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <div className={`shadow-pix-static ${className}`}>
      <div className="pix-lg bg-line-strong p-px">
        <div className="pix-lg overflow-hidden bg-surface">
          <div className="flex items-center gap-3 border-b border-line bg-raised px-4 py-2.5">
            <div className="flex gap-1.5" aria-hidden="true">
              <span className="size-2.5 bg-line-strong" />
              <span className="size-2.5 bg-line-strong" />
              <span className="size-2.5 bg-accent" />
            </div>
            <p className="truncate font-mono text-[12px] text-muted">{title}</p>
          </div>
          {children}
        </div>
      </div>
    </div>
  );
}
