import fs from "node:fs";
import path from "node:path";
import { marked } from "marked";

export type Doc = {
  slug: string;
  title: string;
  blurb: string;
  file: string;
};

export const docs: Doc[] = [
  { slug: "guide", title: "Getting started", blurb: "Build it, boot it, find your way around the desktop and the terminal.", file: "guide.md" },
  { slug: "architecture", title: "Architecture", blurb: "How the kernel, drivers, network stack, window manager and apps fit together.", file: "architecture.md" },
  { slug: "contributing", title: "Contributing", blurb: "Building, testing with QEMU, and how commits and releases are written.", file: "contributing.md" },
  { slug: "changelog", title: "Changelog", blurb: "Every version, what changed and what is still missing.", file: "changelog.md" },
];

export type Heading = { id: string; text: string; depth: number };

const slugify = (s: string) =>
  s
    .toLowerCase()
    .replace(/<[^>]+>/g, "")
    .replace(/&[a-z]+;/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");

export function readContent(file: string) {
  return fs.readFileSync(path.join(process.cwd(), "content", file), "utf8");
}

export function renderMarkdown(src: string) {
  const headings: Heading[] = [];
  const seen = new Map<string, number>();
  const html = (marked.parse(src, { gfm: true, async: false }) as string).replace(
    /<h([23])>([\s\S]*?)<\/h\1>/g,
    (_m, depth: string, inner: string) => {
      const base = slugify(inner) || "section";
      const n = seen.get(base) ?? 0;
      seen.set(base, n + 1);
      const id = n ? `${base}-${n}` : base;
      headings.push({ id, text: inner.replace(/<[^>]+>/g, ""), depth: Number(depth) });
      return `<h${depth} id="${id}"><a href="#${id}">${inner}</a></h${depth}>`;
    },
  );
  return { html, headings };
}

export function getDoc(slug: string) {
  const doc = docs.find((d) => d.slug === slug);
  if (!doc) return null;
  return { doc, ...renderMarkdown(readContent(doc.file)) };
}

export type Release = { version: string; date: string; tagline: string };

export function releases(): Release[] {
  const text = readContent("changelog.md");
  const out: Release[] = [];
  const re = /^## \[([^\]]+)\] - (\S+)\n([^\n]*)/gm;
  let m: RegExpExecArray | null;
  while ((m = re.exec(text))) {
    const tagline = m[3].replace(/\*\*|`/g, "").trim().replace(/\.$/, "");
    if (!tagline || tagline.startsWith("#")) continue;
    out.push({ version: m[1], date: m[2], tagline });
  }
  return out;
}
