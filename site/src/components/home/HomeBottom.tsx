import type { ReactNode } from "react";
import { Button } from "../Button";
import { Container } from "../Container";
import { CoresScene, HistoryScene, HonestScene, PagingScene, RingsScene, RunScene, ScreensScene } from "../lab/Scenes";
import type { releases } from "@/lib/content";
import { site } from "@/lib/site";
import { BentoGrid } from "./BentoGrid";
import "./bottom.css";

export type HomeBottomProps = {
  timeline: ReturnType<typeof releases>;
  works: string[];
  notYet: string[];
};

function Head({ title, lead, tone = "accent" }: { title: string; lead?: ReactNode; tone?: "accent" | "pink" | "cyan" | "amber" }) {
  const c = { accent: "border-accent", pink: "border-pink", cyan: "border-cyan", amber: "border-amber" }[tone];
  return (
    <header>
      <h2 className={`max-w-[16ch] border-l-4 pl-4 font-display text-[34px] font-extrabold leading-[1.02] tracking-[-0.035em] md:text-[clamp(44px,5.4vw,72px)] ${c}`}>{title}</h2>
      {lead && <p className="mt-5 max-w-[56ch] pl-5 text-[17px] leading-relaxed text-muted md:text-[18px]">{lead}</p>}
    </header>
  );
}

export function HomeBottom({ timeline, works, notYet }: HomeBottomProps) {
  return (
    <>
      <section id="inside" className="relative border-t border-line py-20 md:py-32">
        <Container className="max-w-[1240px]">
          <Head tone="cyan" title="All of it is Rust, and all of it is ours." lead="Kernel, drivers, network stack, window manager, browser and package manager. No libc, no std." />
          <div className="mt-12 md:mt-16">
            <BentoGrid />
          </div>
        </Container>
      </section>

      <RingsScene />
      <PagingScene />
      <CoresScene />
      <ScreensScene />
      <RunScene />
      <HistoryScene items={timeline} />
      <HonestScene works={works} notYet={notYet} />

      <section id="download" className="relative overflow-hidden border-t border-line pb-28 pt-24 md:pb-44 md:pt-40">
        <div className="hb-cta-grid absolute inset-0" aria-hidden="true" />
        <Container className="relative max-w-[1240px] text-center">
          <p className="font-mono text-[13px] text-muted">
            v{site.version}, {(site.stats.rustLines / 1000).toFixed(1)}k lines of Rust, {site.stats.releases} releases
          </p>
          <h2 className="mt-4 font-display text-[clamp(64px,17vw,220px)] font-extrabold leading-[0.85] tracking-[-0.05em]">Boot it.</h2>
          <p className="mx-auto mt-8 max-w-[46ch] text-[18px] leading-relaxed text-muted md:text-[20px]">Grab the ISO and run it in QEMU, or build it yourself in a few minutes.</p>
          <div className="mt-10 flex flex-wrap items-center justify-center gap-3">
            <Button href="/download" className="!h-12 !px-6 !text-[15px]">
              Download the ISO
            </Button>
            <Button href="/docs/guide" variant="secondary" className="!h-12 !px-6 !text-[15px]">
              Read the guide
            </Button>
            <Button href={site.repo} variant="ghost" className="!h-12 !px-6 !text-[15px]">
              Source on GitHub
            </Button>
          </div>
          <div className="hb-march mx-auto mt-16 h-[6px] max-w-sm" aria-hidden="true" />
        </Container>
      </section>
    </>
  );
}
