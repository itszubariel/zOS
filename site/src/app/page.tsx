import fs from "node:fs";
import path from "node:path";
import { Badge } from "@/components/Badge";
import { BootIntro } from "@/components/BootIntro";
import { Button } from "@/components/Button";
import { Container } from "@/components/Container";
import { CountUp } from "@/components/CountUp";
import { Reveal } from "@/components/Reveal";
import { Section } from "@/components/Section";
import { CoresScene, HistoryScene, HonestScene, PagingScene, RingsScene, RunScene, ScreensScene } from "@/components/lab/Scenes";
import { AddressRail } from "@/components/lab/AddressRail";
import { CoreMeters } from "@/components/lab/CoreMeters";
import { Framebuffer } from "@/components/lab/Framebuffer";
import { BootScroll } from "@/components/lab/BootScroll";
import { BootStream } from "@/components/lab/BootStream";
import { LayerStack } from "@/components/lab/LayerStack";
import { Monitor } from "@/components/lab/Monitor";
import { Panic } from "@/components/lab/Panic";
import { PixelField } from "@/components/lab/PixelField";
import { PixelWord } from "@/components/lab/PixelWord";
import { MiniDesktop } from "@/components/sim/MiniDesktop";
import { releases } from "@/lib/content";
import { motdFor } from "@/lib/motd";
import { packageIndex } from "@/lib/packages";
import { site } from "@/lib/site";

const works = [
  "Boots from an ISO in QEMU on x86_64",
  "A graphical desktop with thirteen apps",
  "DHCP, DNS, IPv4 and IPv6, HTTPS with verified certificates",
  "Programs in user mode with memory protection",
  "Every CPU core starts and can run parallel jobs",
  "Sound through an AC'97 card",
  "Installing packages with verified hashes",
];

const notYet = [
  "Real hardware: USB, SATA, NVMe and sound have only run in QEMU",
  "The browser has no JavaScript, external stylesheets, tables or flexbox",
  "Servers that only speak TLS 1.2 fail to connect",
  "Terminal, Notes and Snake still run inside the kernel",
  "Intel HD Audio, which most real PCs use, is missing",
  "The desktop itself runs on one core",
  "Packages are hashed, not signed",
];

export default function Home() {
  const index = packageIndex();
  const cheat = fs.readFileSync(path.join(process.cwd(), "public", "pkg", "files", "cheatsheet", "cheatsheet.txt"), "utf8");
  const simData = {
    version: site.version,
    released: site.stats.date,
    motd: motdFor(new Date()),
    pkgs: index.packages,
    cheatsheet: cheat,
  };
  const timeline = releases().slice(0, 10);

  return (
    <>
      <BootIntro version={site.version} />
      <AddressRail />
      <Panic version={site.version} />

      <section className="relative overflow-hidden border-b border-line">
        <PixelField />
        <Container className="relative py-12 md:py-20">
          <h1 className="sr-only">zOS - an operating system written in Rust</h1>
          <div className="grid items-center gap-12 lg:grid-cols-[1.15fr_1fr]">
            <div>
              <div className="rise mb-8 flex flex-wrap items-center gap-2">
                <Badge tone="accent">
                  <span className="ping relative size-1.5 rounded-full bg-accent" />v{site.version}
                </Badge>
                <Badge>Rust</Badge>
                <Badge>no libc, no std</Badge>
              </div>
              <PixelWord />
              <p className="rise mt-10 max-w-2xl text-[26px] font-medium leading-[1.2] tracking-[-0.02em] [animation-delay:1.1s] sm:text-[34px]">
                An operating system that draws{" "}
                <span className="relative inline-block">
                  <span className="relative z-10">every pixel</span>
                  <span className="absolute inset-x-0 bottom-[0.08em] h-[0.42em] origin-left bg-accent/40 [animation:bar-in_0.9s_1.6s_cubic-bezier(0.2,0.7,0.2,1)_both]" />
                </span>{" "}
                itself.
              </p>
              <p className="rise mt-5 max-w-xl text-[17px] leading-relaxed text-muted [animation-delay:1.25s]">
                Its own kernel, drivers, TCP/IP, TLS, window manager, package manager and a tiny browser, all in Rust. Move your mouse over the dots, click to
                make ripples.
              </p>
              <div className="rise mt-8 flex flex-wrap gap-3 [animation-delay:1.4s]">
                <Button href="#play">Try it right here</Button>
                <Button href="/download" variant="secondary">
                  Download
                </Button>
                <Button href={site.repo} variant="ghost">
                  GitHub
                </Button>
              </div>
            </div>
            <div className="rise hidden space-y-8 [animation-delay:1.6s] lg:block">
              <div className="pix border border-line bg-canvas/70 p-5 backdrop-blur-sm">
                <BootStream />
              </div>
              <CoreMeters />
            </div>
          </div>
          <div className="rise mt-16 [animation-delay:1.8s]">
            <Framebuffer />
          </div>
        </Container>
      </section>

      <section className="border-b border-line">
        <Container>
          <dl className="grid grid-cols-2 divide-line md:grid-cols-4 md:divide-x">
            {[
              { v: site.stats.rustLines / 1000, d: 1, s: "k", l: "lines of Rust", w: 1 },
              { v: site.stats.crates, d: 0, s: "", l: "crates", w: 0.4 },
              { v: site.stats.releases, d: 0, s: "", l: "versions", w: 0.75 },
              { v: 13, d: 0, s: "", l: "desktop apps", w: 0.55 },
            ].map((s, i) => (
              <Reveal key={s.l} delay={i * 110} className="px-2 py-9 md:px-8 md:first:pl-0">
                <div className="flex flex-col" style={{ ["--w" as string]: s.w }}>
                  <dt className="order-2 mt-1 font-mono text-label text-muted">{s.l}</dt>
                  <dd className="font-mono text-3xl font-semibold tracking-tight md:text-5xl">
                    <CountUp to={s.v} decimals={s.d} suffix={s.s} />
                    <span className="stat-bar" />
                  </dd>
                </div>
              </Reveal>
            ))}
          </dl>
        </Container>
      </section>

      <BootScroll />

      <LayerStack />

      <Section
        id="play"
        eyebrow="0x0000_0000_0040_0000 / play"
        title="A tiny zOS, in this page."
        lead="Type commands, drag the windows, install a package, or play Snake. It is a simulation that prints the real command output."
      >
        <Monitor>
          <MiniDesktop data={simData} />
        </Monitor>
      </Section>

      <RingsScene />

      <PagingScene />

      <CoresScene />

      <ScreensScene />

      <RunScene />

      <HistoryScene items={timeline} />

      <HonestScene works={works} notYet={notYet} />
    </>
  );
}
