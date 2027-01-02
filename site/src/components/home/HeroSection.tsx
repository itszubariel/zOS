import { Badge } from "@/components/Badge";
import { Button } from "@/components/Button";
import { Container } from "@/components/Container";
import { BootStream } from "@/components/lab/BootStream";
import { CoreMeters } from "@/components/lab/CoreMeters";
import { Framebuffer } from "@/components/lab/Framebuffer";
import { PixelField } from "@/components/lab/PixelField";
import { PixelWord } from "@/components/lab/PixelWord";
import { site } from "@/lib/site";
import "./hero.css";

export function HeroSection() {
  return (
    <section className="relative overflow-hidden border-b border-line">
      <PixelField />
      <Container className="relative py-10 sm:py-14 lg:py-20">
        <div className="grid items-center gap-12 lg:grid-cols-12 lg:gap-8">
          <div className="lg:col-span-6">
            <div className="hz-rise mb-7 flex flex-wrap items-center gap-2" style={{ "--d": "0.15s" } as React.CSSProperties}>
              <Badge tone="accent">v{site.version}</Badge>
              <Badge>Rust</Badge>
              <Badge>no libc, no std</Badge>
            </div>
            <PixelWord className="max-w-[300px] sm:max-w-[440px]" />
            <h1 className="hz-rise mt-8 max-w-[15ch] font-display text-[clamp(2.15rem,4.4vw,4rem)] font-extrabold leading-[1.02] tracking-[-0.035em] sm:max-w-[18ch]" style={{ "--d": "1.1s" } as React.CSSProperties}>
              <span className="sr-only">zOS: </span>An operating system that draws{" "}
              <span className="relative inline-block">
                <span className="relative z-10">every pixel</span>
                <span className="hz-bar absolute inset-x-0 bottom-[0.06em] z-0 h-[0.38em] bg-pink/55" />
              </span>{" "}
              itself.
            </h1>
            <p className="hz-rise mt-6 max-w-[34rem] text-[17px] leading-relaxed text-muted" style={{ "--d": "1.3s" } as React.CSSProperties}>
              Its own kernel, drivers, TCP/IP, TLS, window manager, package manager and a tiny browser, all in Rust. Move your cursor over the dots to paint,
              click to ripple.
            </p>
            <div className="hz-rise mt-8 flex flex-wrap gap-3" style={{ "--d": "1.5s" } as React.CSSProperties}>
              <Button href="/download">Download the ISO</Button>
              <Button href="/docs/guide" variant="secondary">
                Read the guide
              </Button>
              <Button href={site.repo} variant="ghost">
                Source on GitHub
              </Button>
            </div>
          </div>
          <div className="lg:col-span-6 lg:-mr-6 lg:mt-10 xl:-mr-10">
            <Framebuffer>
              <div className="hz-rise absolute -left-14 -bottom-14 z-10 hidden w-[20rem] border border-line-strong bg-canvas/90 p-4 backdrop-blur-sm [box-shadow:6px_6px_0_0_color-mix(in_srgb,var(--c-pink)_22%,transparent)] [transform:translateZ(70px)] lg:block" style={{ "--d": "2.2s" } as React.CSSProperties}>
                <BootStream />
              </div>
              <div className="hz-rise absolute -top-16 right-6 z-10 hidden w-[16rem] border border-line-strong bg-canvas/90 p-4 backdrop-blur-sm [box-shadow:6px_6px_0_0_color-mix(in_srgb,var(--c-accent)_22%,transparent)] [transform:translateZ(110px)] xl:block" style={{ "--d": "2.5s" } as React.CSSProperties}>
                <CoreMeters />
              </div>
            </Framebuffer>
          </div>
        </div>
      </Container>
    </section>
  );
}
