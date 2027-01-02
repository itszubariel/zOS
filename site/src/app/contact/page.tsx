import type { Metadata } from "next";
import Link from "next/link";
import { UtilHeader } from "@/components/util/UtilHeader";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Contact",
  description: "How to reach the zOS project: issues, discussions and security reports.",
};

const items = [
  {
    title: "Bugs and ideas",
    body: "Open an issue. Say which version you ran, what you did and what you expected, and include the QEMU command if you have it.",
    href: `${site.repo}/issues/new`,
    cta: "New issue",
    external: true,
  },
  {
    title: "Contributing",
    body: "Changes are welcome. The contributing guide covers building, testing in QEMU and how commits are written.",
    href: "/docs/contributing",
    cta: "Read the guide",
    external: false,
  },
  {
    title: "Security",
    body: "If you find a security problem, open an issue that says you have one and leave the details out. I will arrange a private way to receive them.",
    href: `${site.repo}/issues`,
    cta: "Issues",
    external: true,
  },
];

export default function Contact() {
  return (
    <>
      <UtilHeader title="Get in touch." lead="zOS lives on GitHub, so that is where questions, bugs and ideas go." />
      <div className="mx-auto w-full max-w-[1240px] px-5 py-14 sm:px-8 md:py-20">
        <ul className="border-t border-line-strong">
          {items.map((it) => {
            const cls = "group grid gap-4 border-b border-line py-8 transition-colors hover:bg-surface md:grid-cols-12 md:gap-12 md:px-4 md:py-10";
            const inner = (
              <>
                <h2 className="font-display text-[28px] font-bold tracking-[-0.03em] md:col-span-4 md:text-[32px]">{it.title}</h2>
                <p className="max-w-[56ch] text-[17px] leading-[1.6] text-muted md:col-span-6">{it.body}</p>
                <span className="text-[15px] font-medium text-accent underline decoration-transparent underline-offset-4 transition-all group-hover:decoration-accent md:col-span-2 md:text-right">
                  {it.cta}
                </span>
              </>
            );
            return (
              <li key={it.title}>
                {it.external ? (
                  <a href={it.href} target="_blank" rel="noreferrer" className={cls}>
                    {inner}
                  </a>
                ) : (
                  <Link href={it.href} className={cls}>
                    {inner}
                  </Link>
                )}
              </li>
            );
          })}
        </ul>
      </div>
    </>
  );
}
