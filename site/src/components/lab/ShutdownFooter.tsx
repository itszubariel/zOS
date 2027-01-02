"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { footerGroups, site } from "@/lib/site";
import { Button } from "../Button";
import { Container } from "../Container";
import { Logo } from "../Logo";
import { Magnetic } from "../ui/Magnetic";
import { PixelWordmark } from "../ui/PixelWordmark";

export function ShutdownFooter() {
  const home = usePathname() === "/";
  return (
    <footer className="relative overflow-hidden border-t border-line bg-canvas">
      <div className="pixrule absolute inset-x-0 top-0" aria-hidden="true" />
      <Container className="relative pb-10 pt-24 md:pt-36">
        {!home && (
        <div className="mx-auto max-w-3xl text-center">
          <h2 className="font-display text-[44px] font-extrabold leading-[0.95] tracking-[-0.032em] text-balance sm:text-[72px] md:text-[96px]">
            Boot it yourself.
          </h2>
          <p className="mx-auto mt-6 max-w-[48ch] text-[17px] leading-relaxed text-muted md:text-[19px]">
            One ISO, a virtual machine or a spare PC, and the source is open. zOS {site.version} is ready when you are.
          </p>
          <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
            <Magnetic>
              <Button href="/download">Download the ISO</Button>
            </Magnetic>
            <Button href="/docs" variant="secondary">
              Read the docs
            </Button>
          </div>
        </div>
        )}

        <div className={`grid gap-12 md:grid-cols-[1.2fr_2fr] ${home ? "" : "mt-24 border-t border-line pt-12 md:mt-32"}`}>
          <div>
            <p className="flex items-center gap-2.5 font-display text-[22px] font-bold tracking-[-0.03em]">
              <Logo size={26} />
              zOS
            </p>
            <p className="mt-3 max-w-[32ch] text-[15px] leading-relaxed text-muted">{site.tagline}</p>
            <button
              type="button"
              onClick={() => window.scrollTo({ top: 0, behavior: "smooth" })}
              className="link-scramble mt-6 font-mono text-[13px] text-muted hover:text-fg"
            >
              Reboot (back to top)
            </button>
          </div>
          <div className="grid grid-cols-2 gap-8 sm:grid-cols-3">
            {footerGroups.map((g) => (
              <div key={g.title}>
                <p className="mb-4 text-[15px] font-medium text-fg">{g.title}</p>
                <ul className="space-y-2.5">
                  {g.links.map((l) => (
                    <li key={l.href}>
                      {l.external ? (
                        <a
                          href={l.href}
                          className="link-scramble text-[15px] text-muted hover:text-fg"
                          {...(l.href.startsWith("http") ? { target: "_blank", rel: "noreferrer" } : {})}
                        >
                          {l.label}
                        </a>
                      ) : (
                        <Link href={l.href} className="link-scramble text-[15px] text-muted hover:text-fg">
                          {l.label}
                        </Link>
                      )}
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        </div>

        <div className="mt-16 flex flex-col gap-2 border-t border-line pt-6 text-[13px] text-muted sm:flex-row sm:justify-between">
          <p className="max-w-[56ch]">zOS is an independent hobby project and is not related to IBM or its z/OS.</p>
          <p>
            © 2026 zOS, grown at{" "}
            <a
              href="https://zerogrove.com"
              target="_blank"
              rel="noreferrer"
              className="underline decoration-line-strong underline-offset-4 transition-colors hover:text-fg"
            >
              Zerogrove
            </a>
          </p>
        </div>

        <div className="mt-12 md:mt-16">
          <PixelWordmark />
        </div>
      </Container>
    </footer>
  );
}
