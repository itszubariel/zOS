import type { Metadata } from "next";
import Link from "next/link";
import { Card } from "@/components/Card";
import { PageHero } from "@/components/PageHero";
import { Container } from "@/components/Container";
import { Reveal } from "@/components/Reveal";
import { docs } from "@/lib/content";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Guides, architecture notes and the changelog for zOS.",
};

export default function DocsIndex() {
  return (
    <>
    <PageHero eyebrow="wiki.zosrs.com" title="Documentation" lead="Everything here is generated from the files in the repository, so it matches the code." />
    <Container className="py-12 md:py-16">
      <div className="grid gap-4 sm:grid-cols-2">
        {docs.map((d, i) => (
          <Reveal key={d.slug} delay={i * 80} className="h-full">
          <Link href={`/docs/${d.slug}`} className="group block h-full">
            <Card interactive className="h-full">
              <div className="flex items-baseline justify-between">
                <h2 className="font-mono text-[15px] font-semibold">{d.title}</h2>
                <span className="font-mono text-[12px] text-muted transition-all group-hover:translate-x-1 group-hover:text-accent">{String(i + 1).padStart(2, "0")} &rarr;</span>
              </div>
              <p className="mt-2 text-[15px] leading-relaxed text-muted">{d.blurb}</p>
            </Card>
          </Link>
          </Reveal>
        ))}
      </div>
    </Container>
    </>
  );
}
