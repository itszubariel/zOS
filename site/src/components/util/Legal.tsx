import type { ReactNode } from "react";
import Link from "next/link";
import { UtilHeader } from "./UtilHeader";

const others = [
  { href: "/privacy", label: "Privacy" },
  { href: "/terms", label: "Terms" },
  { href: "/contact", label: "Contact" },
];

export function Legal({
  title,
  current,
  toc,
  children,
}: {
  title: string;
  current: string;
  toc: { id: string; label: string }[];
  children: ReactNode;
}) {
  return (
    <>
      <UtilHeader title={title} />
      <div className="mx-auto grid w-full max-w-[1240px] gap-10 px-5 py-14 sm:px-8 md:py-20 lg:grid-cols-12 lg:gap-12">
        <aside className="lg:col-span-4">
          <nav aria-label="On this page" className="lg:sticky lg:top-28">
            <p className="text-[15px] font-semibold">On this page</p>
            <ul className="mt-3 border-l border-line-strong">
              {toc.map((t) => (
                <li key={t.id}>
                  <a href={`#${t.id}`} className="-ml-px block border-l border-transparent py-1.5 pl-4 text-[15px] text-muted hover:border-accent hover:text-accent">
                    {t.label}
                  </a>
                </li>
              ))}
            </ul>
            <p className="mt-8 text-[15px] font-semibold">Other pages</p>
            <ul className="mt-3 flex flex-wrap gap-x-5 gap-y-2 text-[15px]">
              {others
                .filter((o) => o.href !== current)
                .map((o) => (
                  <li key={o.href}>
                    <Link href={o.href} className="text-muted underline decoration-line-strong underline-offset-4 hover:text-accent hover:decoration-accent">
                      {o.label}
                    </Link>
                  </li>
                ))}
            </ul>
          </nav>
        </aside>
        <div className="prose-zos min-w-0 max-w-[68ch] lg:col-span-8 lg:col-start-5 [&_h2]:scroll-mt-28 [&>h2:first-of-type]:mt-0 [&>h2:first-of-type]:border-t-0 [&>h2:first-of-type]:pt-0">
          {children}
        </div>
      </div>
    </>
  );
}
