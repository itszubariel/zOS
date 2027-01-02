import type { Metadata } from "next";
import Link from "next/link";
import { PageHero } from "@/components/PageHero";
import { docs, readContent, releases, renderMarkdown } from "@/lib/content";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Documentation",
  description: "Guides, architecture notes and the changelog for zOS.",
};

const covers: Record<string, string[]> = {
  guide: ["Building the ISO", "Booting in QEMU", "Desktop and terminal"],
  architecture: ["Kernel and drivers", "Network stack", "Window manager"],
  contributing: ["Building and testing", "Commit style", "Releases"],
  changelog: ["Every version", "What changed", "Known issues"],
};

function stats(file: string) {
  const text = readContent(file);
  const words = text.split(/\s+/).filter(Boolean).length;
  const sections = renderMarkdown(text).headings.filter((h) => h.depth === 2).length;
  return { minutes: Math.max(1, Math.round(words / 220)), sections };
}

export default function DocsIndex() {
  const rel = releases()[0];
  const items = docs.map((d) => ({ ...d, ...stats(d.file) }));
  const [first, ...rest] = items;
  const quick = [
    { href: "/docs/guide", title: "Build it from source", body: "Toolchain, make targets and the QEMU command." },
    { href: "/download", title: "Boot a prebuilt ISO", body: "Skip the build and run a release in QEMU." },
    { href: "/packages", title: "Install packages", body: "What the pkg command can fetch, and how it is verified." },
    { href: site.repo, title: "Read the source", body: "Everything on these pages lives in the repository." },
  ];
  return (
    <>
      <PageHero
        addr="0x0000"
        eyebrow="/docs"
        title="Documentation"
        lead="Four documents, all generated from the markdown files in the repository, so what you read here is what the code does."
      />
      <div className="mx-auto w-full max-w-[1240px] px-5 py-14 sm:px-8 md:py-24">
        <div className="grid gap-5 lg:grid-cols-12">
          <Link href={`/docs/${first.slug}`} className="zx-panel zx-panel-hover group flex flex-col p-6 sm:p-8 lg:col-span-7">
            <p className="font-mono text-[13px] text-accent">Start here</p>
            <h2 className="font-display mt-3 text-[clamp(2rem,4vw,3rem)] font-extrabold leading-none tracking-[-0.035em]">{first.title}</h2>
            <p className="mt-4 max-w-[48ch] text-[17px] leading-relaxed text-muted">{first.blurb}</p>
            <ul className="mt-6 flex flex-wrap gap-2">
              {covers[first.slug]?.map((c) => (
                <li key={c} className="zx-chip">
                  {c}
                </li>
              ))}
            </ul>
            <p className="mt-auto pt-10 font-mono text-[13px] text-muted">
              {first.minutes} min read, {first.sections} sections
              <span className="ml-3 text-accent transition-transform group-hover:translate-x-1 inline-block">Read</span>
            </p>
          </Link>
          <div className="grid gap-5 lg:col-span-5">
            {rest.map((d) => (
              <Link key={d.slug} href={`/docs/${d.slug}`} className="zx-panel zx-panel-hover group p-5 sm:p-6">
                <div className="flex items-baseline justify-between gap-4">
                  <h2 className="font-display text-2xl font-bold tracking-[-0.03em]">{d.title}</h2>
                  <span className="shrink-0 font-mono text-[12px] text-muted">{d.minutes} min</span>
                </div>
                <p className="mt-2 text-[15px] leading-relaxed text-muted">{d.blurb}</p>
                <ul className="mt-4 flex flex-wrap gap-2">
                  {covers[d.slug]?.map((c) => (
                    <li key={c} className="zx-chip">
                      {c}
                    </li>
                  ))}
                </ul>
              </Link>
            ))}
          </div>
        </div>

        <div className="mt-20 grid gap-10 lg:grid-cols-12">
          <div className="lg:col-span-4">
            <h2 className="font-display text-3xl font-extrabold tracking-[-0.035em]">Quick links</h2>
            <p className="mt-3 max-w-[34ch] text-[15px] leading-relaxed text-muted">The four things people usually come here to do.</p>
          </div>
          <ul className="grid gap-px border border-line bg-line sm:grid-cols-2 lg:col-span-8">
            {quick.map((q) => (
              <li key={q.href} className="bg-canvas">
                <Link
                  href={q.href}
                  {...(q.href.startsWith("http") ? { target: "_blank", rel: "noreferrer" } : {})}
                  className="group block h-full p-5 transition-colors hover:bg-surface"
                >
                  <span className="font-display text-lg font-bold tracking-[-0.02em] group-hover:text-accent">{q.title}</span>
                  <span className="mt-1.5 block text-[15px] leading-relaxed text-muted">{q.body}</span>
                </Link>
              </li>
            ))}
          </ul>
        </div>

        {rel && (
          <Link href="/docs/changelog" className="zx-panel zx-panel-hover mt-16 grid gap-3 p-6 sm:grid-cols-[auto_1fr] sm:items-center sm:gap-8 sm:p-8">
            <div>
              <p className="font-display text-4xl font-extrabold tracking-[-0.035em]">v{rel.version}</p>
              <p className="mt-1 font-mono text-[13px] text-muted">{rel.date}</p>
            </div>
            <p className="max-w-[60ch] text-[17px] leading-relaxed">
              <span className="text-muted">Latest in the changelog. </span>
              {rel.tagline}.
            </p>
          </Link>
        )}
      </div>
    </>
  );
}
