import type { Metadata } from "next";
import { notFound } from "next/navigation";
import Link from "next/link";
import { Container } from "@/components/Container";
import { Prose } from "@/components/Prose";
import { ProseReveal } from "@/components/ProseReveal";
import { TocSpy } from "@/components/TocSpy";
import { docs, getDoc } from "@/lib/content";

export function generateStaticParams() {
  return docs.map((d) => ({ slug: d.slug }));
}

export async function generateMetadata({ params }: PageProps<"/docs/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const doc = docs.find((d) => d.slug === slug);
  return doc ? { title: doc.title, description: doc.blurb } : {};
}

export default async function DocPage({ params }: PageProps<"/docs/[slug]">) {
  const { slug } = await params;
  const data = getDoc(slug);
  if (!data) notFound();
  const toc = data.headings.filter((h) => h.depth === 2).slice(0, 24);

  return (
    <Container className="grid gap-10 py-12 md:py-16 lg:grid-cols-[13rem_minmax(0,1fr)_13rem] lg:gap-12">
      <aside className="lg:sticky lg:top-24 lg:self-start">
        <p className="mb-3 font-mono text-label font-medium text-muted">Docs</p>
        <ul className="flex flex-wrap gap-x-4 gap-y-1 lg:block lg:space-y-1">
          {docs.map((d) => (
            <li key={d.slug}>
              <Link
                href={`/docs/${d.slug}`}
                className={`block rounded-sm py-1 text-sm transition-all hover:translate-x-1 hover:text-fg ${
                  d.slug === slug ? "text-accent" : "text-muted"
                }`}
                aria-current={d.slug === slug ? "page" : undefined}
              >
                {d.title}
              </Link>
            </li>
          ))}
        </ul>
      </aside>
      <ProseReveal className="min-w-0 max-w-3xl">
        <article>
          <Prose html={data.html} />
        </article>
      </ProseReveal>
      {toc.length > 1 && (
        <aside className="hidden lg:block lg:sticky lg:top-24 lg:self-start">
          <p className="mb-3 font-mono text-label font-medium text-muted">On this page</p>
          <TocSpy items={toc.map((h) => ({ id: h.id, text: h.text }))} />
        </aside>
      )}
    </Container>
  );
}
