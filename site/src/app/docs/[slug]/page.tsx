import type { Metadata } from "next";
import { notFound } from "next/navigation";
import Link from "next/link";
import { Prose } from "@/components/Prose";
import { TocSpy } from "@/components/TocSpy";
import { DocBody } from "@/components/docs/DocBody";
import { docs, getDoc, releases } from "@/lib/content";

export function generateStaticParams() {
  return docs.map((d) => ({ slug: d.slug }));
}

export async function generateMetadata({ params }: PageProps<"/docs/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const doc = docs.find((d) => d.slug === slug);
  return doc ? { title: doc.title, description: doc.blurb } : {};
}

function decorateChangelog(html: string) {
  return html.replace(
    /<h2 id="([^"]+)"><a href="#[^"]+">\[?([^\]<\s]+)\]?\s*-\s*([^<]+)<\/a><\/h2>/g,
    (_m, id: string, ver: string, date: string) =>
      `<h2 id="${id}"><a href="#${id}"><span class="cl-ver">v${ver}</span><span class="cl-date">${date.trim()}</span></a></h2>`,
  );
}

export default async function DocPage({ params }: PageProps<"/docs/[slug]">) {
  const { slug } = await params;
  const data = getDoc(slug);
  if (!data) notFound();
  const isLog = slug === "changelog";
  const words = data.html.replace(/<[^>]+>/g, " ").split(/\s+/).filter(Boolean).length;
  const minutes = Math.max(1, Math.round(words / 220));
  const body = (isLog ? decorateChangelog(data.html) : data.html).replace(/^\s*<h1[^>]*>[\s\S]*?<\/h1>/, "");
  const h2 = data.headings.filter((h) => h.depth === 2);
  const toc: { id: string; text: string; meta?: string }[] = isLog
    ? h2.map((h) => {
        const m = h.text.match(/^\[?([^\]\s]+)\]?\s*-\s*(\S+)/);
        return { id: h.id, text: m ? `v${m[1]}` : h.text, meta: m?.[2].slice(5) };
      })
    : h2.slice(0, 30).map((h) => ({ id: h.id, text: h.text }));
  const idx = docs.findIndex((d) => d.slug === slug);
  const prev = docs[idx - 1];
  const next = docs[idx + 1];
  const latest = isLog ? releases()[0] : null;

  return (
    <>
      <header className="relative border-b border-line">
        <div className="zx-grid pointer-events-none absolute inset-0" aria-hidden="true" />
        <div className="relative mx-auto w-full max-w-[1240px] px-5 pb-10 pt-12 sm:px-8 md:pb-14 md:pt-20">
          <p className="mb-5 flex flex-wrap items-center gap-x-2 font-mono text-[13px] text-muted">
            <span className="inline-block size-2 bg-accent" aria-hidden="true" />
            <Link href="/docs" className="hover:text-fg">
              docs
            </Link>
            <span aria-hidden="true">/</span>
            <span className="text-fg">{slug}</span>
          </p>
          <h1 className="font-display max-w-4xl text-[clamp(2.4rem,6vw,4.5rem)] font-extrabold leading-[1] tracking-[-0.035em]">{data.doc.title}</h1>
          <p className="mt-5 max-w-[56ch] text-[17px] leading-relaxed text-muted">{data.doc.blurb}</p>
          <p className="mt-5 font-mono text-[13px] text-muted">
            {minutes} min read, {h2.length} {isLog ? "versions" : "sections"}
            {latest && `, latest v${latest.version}`}
          </p>
        </div>
      </header>

      <div className="mx-auto grid w-full max-w-[1240px] gap-10 px-5 py-12 sm:px-8 md:py-16 lg:grid-cols-[12rem_minmax(0,1fr)_14rem] lg:gap-12">
        <aside className="lg:sticky lg:top-24 lg:self-start">
          <nav aria-label="Documentation">
            <ul className="flex flex-wrap gap-2 lg:block lg:space-y-px">
              {docs.map((d) => (
                <li key={d.slug}>
                  <Link
                    href={`/docs/${d.slug}`}
                    aria-current={d.slug === slug ? "page" : undefined}
                    className={`block border px-3 py-1.5 text-[14px] transition-colors lg:border-0 lg:border-l-2 lg:px-3 ${
                      d.slug === slug ? "border-accent text-fg" : "border-line text-muted hover:text-fg lg:border-transparent"
                    }`}
                  >
                    {d.title}
                  </Link>
                </li>
              ))}
            </ul>
          </nav>
        </aside>

        <div className="min-w-0">
          {toc.length > 1 && (
            <details className="mb-8 border border-line bg-surface lg:hidden">
              <summary className="cursor-pointer px-4 py-3 text-[14px]">{isLog ? "Jump to version" : "On this page"}</summary>
              <ul className="max-h-64 space-y-px overflow-y-auto border-t border-line p-2">
                {toc.map((h) => (
                  <li key={h.id}>
                    <a href={`#${h.id}`} className="flex justify-between gap-3 px-2 py-1.5 text-[14px] text-muted hover:text-fg">
                      <span>{h.text}</span>
                      {h.meta && <span className="font-mono text-[12px]">{h.meta}</span>}
                    </a>
                  </li>
                ))}
              </ul>
            </details>
          )}
          <DocBody className={`doc-prose ${isLog ? "doc-changelog" : ""}`}>
            <article>
              <Prose html={body} />
            </article>
          </DocBody>

          <nav aria-label="More documentation" className="mt-20 grid gap-4 border-t border-line pt-8 sm:grid-cols-2">
            {prev ? (
              <Link href={`/docs/${prev.slug}`} className="zx-panel zx-panel-hover p-5">
                <span className="text-[13px] text-muted">Previous</span>
                <span className="font-display mt-1 block text-xl font-bold tracking-[-0.02em]">{prev.title}</span>
              </Link>
            ) : (
              <span />
            )}
            {next && (
              <Link href={`/docs/${next.slug}`} className="zx-panel zx-panel-hover p-5 sm:text-right">
                <span className="text-[13px] text-muted">Next</span>
                <span className="font-display mt-1 block text-xl font-bold tracking-[-0.02em]">{next.title}</span>
              </Link>
            )}
          </nav>
        </div>

        {toc.length > 1 && (
          <aside className="hidden lg:sticky lg:top-24 lg:block lg:self-start">
            <p className="mb-3 text-[13px] text-muted">{isLog ? "Jump to version" : "On this page"}</p>
            <TocSpy items={toc} />
          </aside>
        )}
      </div>
    </>
  );
}
