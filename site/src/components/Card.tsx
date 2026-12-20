import type { ReactNode } from "react";

export function Card({
  children,
  className = "",
  interactive = false,
}: {
  children: ReactNode;
  className?: string;
  interactive?: boolean;
}) {
  return (
    <div
      className={`rounded-md border border-line bg-surface p-6 ${
        interactive ? "card-fx hover:bg-raised" : ""
      } ${className}`}
    >
      {children}
    </div>
  );
}
