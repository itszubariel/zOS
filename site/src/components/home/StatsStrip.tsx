import { Container } from "@/components/Container";
import { CountUp } from "@/components/CountUp";
import { Reveal } from "@/components/Reveal";
import { site } from "@/lib/site";

const SEG = 10;

export function StatsStrip() {
  const items = [
    { v: site.stats.rustLines / 1000, d: 1, s: "k", l: "lines of Rust", f: 1, bar: "bg-accent" },
    { v: site.stats.crates, d: 0, s: "", l: "crates", f: 0.4, bar: "bg-pink" },
    { v: site.stats.releases, d: 0, s: "", l: "versions", f: 0.75, bar: "bg-cyan" },
    { v: 13, d: 0, s: "", l: "desktop apps", f: 0.55, bar: "bg-amber" },
  ];
  return (
    <section className="border-b border-line">
      <Container>
        <dl className="grid grid-cols-2 md:grid-cols-4">
          {items.map((s, i) => (
            <Reveal key={s.l} delay={i * 110} className="border-line px-1 py-9 odd:pr-4 max-md:border-b max-md:[&:nth-last-child(-n+2)]:border-b-0 md:border-l md:px-8 md:first:border-l-0 md:first:pl-0">
              <div className="flex flex-col">
                <dt className="order-3 mt-3 text-[15px] text-muted">{s.l}</dt>
                <dd className="order-1 font-display text-[clamp(2.4rem,6vw,4.75rem)] font-extrabold leading-none tracking-[-0.04em] tabular-nums">
                  <CountUp to={s.v} decimals={s.d} suffix={s.s} />
                </dd>
                <div className="order-2 mt-4 flex max-w-[9rem] gap-[3px]" aria-hidden="true">
                  {Array.from({ length: SEG }, (_, k) => (
                    <span key={k} className={`h-2 flex-1 ${k < Math.round(s.f * SEG) ? s.bar : "bg-raised"}`} />
                  ))}
                </div>
              </div>
            </Reveal>
          ))}
        </dl>
      </Container>
    </section>
  );
}
