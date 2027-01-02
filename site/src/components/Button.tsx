import Link from "next/link";
import type { ReactNode } from "react";

type Variant = "primary" | "secondary" | "ghost";
type Size = "md" | "sm";

const base =
  "pix grow inline-flex items-center justify-center gap-2 font-mono text-[13px] font-medium whitespace-nowrap transition-colors disabled:pointer-events-none disabled:opacity-50";

const variants: Record<Variant, string> = {
  primary: "btn-pix",
  secondary: "bg-line-strong p-px text-fg hover:bg-accent hover:text-accent",
  ghost: "text-muted hover:bg-raised hover:text-fg",
};

const sizes: Record<Size, string> = {
  md: "h-11 px-5",
  sm: "h-9 px-3.5",
};

const wrapShadow: Record<Variant, string> = {
  primary: "shadow-pix",
  secondary: "shadow-pix",
  ghost: "",
};

export function Button({
  href,
  variant = "primary",
  size = "md",
  children,
  className = "",
  ...rest
}: {
  href?: string;
  variant?: Variant;
  size?: Size;
  children: ReactNode;
  className?: string;
} & Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "className">) {
  const secondary = variant === "secondary";
  const cls = `${base} ${variants[variant]} ${secondary ? "" : sizes[size]}`;
  const inner = secondary ? (
    <span className={`pix flex h-full w-full items-center justify-center gap-2 bg-canvas transition-colors hover:bg-raised ${sizes[size]}`}>
      {children}
    </span>
  ) : (
    children
  );
  const wrap = (node: ReactNode) => (
    <span className={`pix-focus inline-flex ${wrapShadow[variant]} ${className}`}>{node}</span>
  );
  const secH = secondary ? (size === "md" ? "h-11" : "h-9") : "";
  if (href) {
    const external = /^https?:/.test(href) || href === "/start";
    return wrap(
      external ? (
        <a href={href} className={`${cls} ${secH}`} {...(href.startsWith("http") ? { target: "_blank", rel: "noreferrer" } : {})}>
          {inner}
        </a>
      ) : (
        <Link href={href} className={`${cls} ${secH}`}>
          {inner}
        </Link>
      ),
    );
  }
  return wrap(
    <button className={`${cls} ${secH}`} {...rest}>
      {inner}
    </button>,
  );
}
