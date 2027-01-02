"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useEffect, useRef, useState } from "react";
import { Logo } from "./Logo";
import { ThemeToggle } from "./ThemeToggle";
import { Container } from "./Container";
import { Button } from "./Button";
import { homeNav, pageNav } from "@/lib/site";

export function Nav() {
  const path = usePathname();
  const [openAt, setOpenAt] = useState<string | null>(null);
  const open = openAt === path;
  const setOpen = (v: boolean) => setOpenAt(v ? path : null);
  const [hidden, setHidden] = useState(false);
  const [condensed, setCondensed] = useState(false);
  const last = useRef(0);
  const openRef = useRef(false);

  useEffect(() => {
    openRef.current = open;
    document.documentElement.style.overflow = open ? "hidden" : "";
    return () => {
      document.documentElement.style.overflow = "";
    };
  }, [open]);

  useEffect(() => {
    let raf = 0;
    const update = () => {
      raf = 0;
      const y = window.scrollY;
      const dy = y - last.current;
      setCondensed(y > 12);
      if (openRef.current || y < 120) setHidden(false);
      else if (dy > 6) setHidden(true);
      else if (dy < -6) setHidden(false);
      if (Math.abs(dy) > 6) last.current = y;
    };
    const onScroll = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      if (raf) cancelAnimationFrame(raf);
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpenAt(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  const isHome = path === "/";
  const links = isHome ? homeNav : pageNav;
  const [spy, setSpy] = useState("");

  useEffect(() => {
    if (!isHome) return;
    let raf = 0;
    const ids = homeNav.filter((l) => l.href.startsWith("#")).map((l) => l.href.slice(1));
    const run = () => {
      raf = 0;
      let cur = "";
      for (const id of ids) {
        const el = document.getElementById(id);
        if (el && el.getBoundingClientRect().top <= window.innerHeight * 0.4) cur = id;
      }
      setSpy(cur);
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(run);
    };
    run();
    window.addEventListener("scroll", on, { passive: true });
    window.addEventListener("resize", on);
    return () => {
      window.removeEventListener("scroll", on);
      window.removeEventListener("resize", on);
      if (raf) cancelAnimationFrame(raf);
    };
  }, [isHome]);

  return (
    <>
    <header
      className="nav-hide sticky top-0 z-50 border-b border-line bg-canvas/85 backdrop-blur-md"
      data-hidden={hidden && !open}
    >
      <Container className={`flex items-center justify-between transition-[height] duration-200 ${condensed ? "h-12" : "h-16"}`}>
        <Link href="/" className="group flex items-center gap-2.5" onClick={() => setOpen(false)} aria-label="zOS home">
          <span className="transition-transform duration-150 group-hover:-translate-y-0.5">
            <Logo size={condensed ? 22 : 26} />
          </span>
          <span className="font-display text-[20px] font-extrabold tracking-[-0.04em]">zOS</span>
        </Link>
        <nav className="hidden items-center md:flex" aria-label="Main">
          {links.map((l) => {
            const local = l.href.startsWith("#");
            const ext = "external" in l && l.external;
            const active = local ? (isHome ? spy : "") === l.href.slice(1) : !ext && l.href !== "/" && (path === l.href || path.startsWith(l.href + "/"));
            const hideSmall = isHome && local;
            const cls = `group relative px-2 py-1.5 text-[14px] transition-colors hover:text-fg xl:px-2.5 ${active ? "text-fg" : "text-muted"} ${hideSmall ? "hidden xl:block" : ""}`;
            const mark = (
              <span
                className={`absolute inset-x-2 bottom-0 h-[3px] bg-accent transition-opacity xl:inset-x-2.5 ${active ? "opacity-100" : "opacity-0 group-hover:opacity-40"}`}
                aria-hidden="true"
              />
            );
            if (local || ext) {
              return (
                <a key={l.href} href={l.href} aria-current={active ? "location" : undefined} className={cls} {...(ext ? { target: "_blank", rel: "noreferrer" } : {})}>
                  {l.label}
                  {mark}
                </a>
              );
            }
            return (
              <Link key={l.href} href={l.href} aria-current={active ? "page" : undefined} className={cls}>
                {l.label}
                {mark}
              </Link>
            );
          })}
        </nav>
        <div className="flex items-center gap-1.5">
          <ThemeToggle />
          <Button href="/download" size="sm" className="ml-1 max-sm:hidden">
            Download the ISO
          </Button>
          <button
            type="button"
            className="grid size-10 place-items-center text-muted hover:text-fg md:hidden"
            aria-label={open ? "Close menu" : "Open menu"}
            aria-expanded={open}
            aria-controls="mobile-menu"
            onClick={() => setOpen(!open)}
          >
            <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor" shapeRendering="crispEdges" aria-hidden="true">
              {open ? (
                <path d="M3 3h3v3H3zM6 6h3v3H6zM9 9h2v2H9zM11 11h3v3h-3zM14 14h3v3h-3zM14 3h3v3h-3zM11 6h3v3h-3zM6 11h3v3H6zM3 14h3v3H3z" />
              ) : (
                <path d="M2 4h16v3H2zM2 9h16v3H2zM2 14h16v3H2z" />
              )}
            </svg>
          </button>
        </div>
      </Container>
    </header>
      {open && (
        <nav
          id="mobile-menu"
          className="fixed inset-x-0 bottom-0 top-12 z-[49] overflow-y-auto bg-canvas md:hidden"
          aria-label="Mobile"
        >
          <Container className="flex flex-col py-6">
            {links.map((l) => {
              const cls = "border-b border-line py-4 font-display text-[32px] font-bold leading-none tracking-[-0.028em] text-fg active:text-accent";
              if (l.href.startsWith("#") || ("external" in l && l.external)) {
                return (
                  <a
                    key={l.href}
                    href={l.href}
                    onClick={() => setOpen(false)}
                    className={cls}
                    {...("external" in l && l.external ? { target: "_blank", rel: "noreferrer" } : {})}
                  >
                    {l.label}
                  </a>
                );
              }
              return (
                <Link key={l.href} href={l.href} onClick={() => setOpen(false)} className={cls}>
                  {l.label}
                </Link>
              );
            })}
            <div className="mt-8">
              <Button href="/download">
                Download the ISO
              </Button>
            </div>
          </Container>
        </nav>
      )}
    </>
  );
}
