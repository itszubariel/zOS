export function Logo({ size = 24 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 32 32" fill="none" aria-hidden="true">
      <rect x="1.5" y="1.5" width="29" height="29" rx="7" fill="var(--c-accent)" />
      <path d="M9.5 10.5h13l-13 11h13" stroke="var(--c-canvas)" strokeWidth="3" strokeLinecap="square" strokeLinejoin="miter" />
    </svg>
  );
}
