import Link from "next/link";
import { site } from "@/lib/site";

const regs = [
  ["rip", "0xffffffff8004b3e0"],
  ["rsp", "0xffffffff80a3fe90"],
  ["cr2", "0x0000000000000404"],
  ["err", "0x0000000000000000"],
];

const trace = ["router::resolve", "site::handle_request", "browser::main_loop"];

const link =
  "inline-flex h-11 items-center border border-line-strong px-5 text-[15px] font-medium text-fg transition-transform hover:border-accent hover:text-accent active:translate-y-0.5";

export default function NotFound() {
  return (
    <main className="mx-auto w-full max-w-[1240px] px-5 pb-24 pt-28 sm:px-8 md:pb-32 md:pt-36">
      <div className="pix border border-danger bg-surface p-6 shadow-[4px_4px_0_0_color-mix(in_srgb,var(--c-pink)_30%,transparent)] md:p-10">
        <p className="font-mono text-[14px] text-pink">*** KERNEL PANIC ***</p>
        <h1 className="mt-5 font-display text-[44px] font-bold leading-[0.98] tracking-[-0.035em] sm:text-[64px] md:text-[96px]">
          Page not found.
        </h1>
        <p className="mt-6 max-w-[56ch] text-[17px] leading-[1.6] text-muted md:text-[19px]">
          There is nothing at this address. The page may have moved, or the address has a typo. Nothing is wrong with your computer.
        </p>

        <div className="mt-10 grid gap-8 border-t border-line pt-8 font-mono text-[13px] leading-relaxed md:grid-cols-2">
          <div>
            <p className="text-muted">zOS {site.version}: exception 404 (page fault)</p>
            <dl className="mt-3 grid grid-cols-[3rem_1fr] gap-y-1">
              {regs.map(([k, v]) => (
                <div key={k} className="contents">
                  <dt className="text-muted">{k}</dt>
                  <dd className="break-all">{v}</dd>
                </div>
              ))}
            </dl>
          </div>
          <div>
            <p className="text-muted">backtrace</p>
            <ol className="mt-3">
              {trace.map((t, i) => (
                <li key={t}>
                  <span className="text-muted">{i}: </span>
                  {t}
                </li>
              ))}
            </ol>
            <p className="mt-4">
              press a link to reboot<span className="ml-1 inline-block h-[1.1em] w-[0.6em] translate-y-[0.2em] bg-accent blink" aria-hidden="true" />
            </p>
          </div>
        </div>

        <div className="mt-10 flex flex-wrap gap-3">
          <Link href="/" className="inline-flex h-11 items-center bg-accent px-5 text-[15px] font-medium text-canvas transition-transform hover:-translate-y-0.5 active:translate-y-0.5">
            Back home
          </Link>
          <Link href="/docs" className={link}>
            Read the docs
          </Link>
          <Link href="/download" className={link}>
            Download the ISO
          </Link>
        </div>
      </div>
      <style>{`@keyframes nf-blink{50%{opacity:0}}.blink{animation:nf-blink 1.06s steps(1) infinite}@media (prefers-reduced-motion:reduce){.blink{animation:none}}`}</style>
    </main>
  );
}
