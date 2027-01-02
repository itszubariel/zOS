import type { Metadata } from "next";
import Link from "next/link";
import fs from "node:fs";
import path from "node:path";
import { StatusBoard } from "@/components/status/StatusBoard";
import { UtilHeader } from "@/components/util/UtilHeader";
import { latestIso, formatSize } from "@/lib/downloads";
import { motdFor } from "@/lib/motd";
import { packageIndex } from "@/lib/packages";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Status",
  description: "What zosrs.com serves to zOS and what it says right now.",
};

export const revalidate = 3600;

export default function Status() {
  const iso = latestIso();
  const pkgs = packageIndex();
  const signed = fs.existsSync(path.join(process.cwd(), "public", "pkg", "index.json.sig"));

  const probes = [
    { key: "latest", name: "/api/latest", what: "Latest version, asked by the zOS update check", now: `version ${site.version}`, url: "/api/latest", kind: "same" as const },
    { key: "motd", name: "/api/motd", what: "Message of the day, printed by the motd command", now: motdFor(new Date()), url: "/api/motd", kind: "same" as const },
    { key: "index", name: "/pkg/index.json", what: "Package index used by pkg", now: `${pkgs.packages.length} packages, updated ${pkgs.updated}`, url: "/pkg/index.json", kind: "same" as const },
    { key: "sig", name: "/pkg/index.json.sig", what: "Ed25519 signature that zOS checks the index against", now: signed ? "signature file present" : "signature file missing", url: "/pkg/index.json.sig", kind: "same" as const },
    { key: "start", name: "/start", what: "Start page written for the zOS browser", now: "serves plain HTML", url: "/start", kind: "same" as const },
    { key: "pkgd", name: "pkg.zosrs.com", what: "Package host", url: "https://pkg.zosrs.com/", kind: "remote" as const },
    { key: "dl", name: "dl.zosrs.com", what: "Download host", url: "https://dl.zosrs.com/", kind: "remote" as const },
    { key: "wiki", name: "wiki.zosrs.com", what: "Wiki", url: "https://wiki.zosrs.com/", kind: "remote" as const },
  ];

  const facts = [
    { k: "Version", v: `v${site.version}` },
    { k: "Latest ISO", v: iso ? `v${iso.version}, ${formatSize(iso.size)}` : "not published yet" },
    { k: "Packages", v: `${pkgs.packages.length}, index of ${pkgs.updated}` },
    { k: "Package index signature", v: signed ? "published" : "missing" },
  ];

  return (
    <>
      <UtilHeader
        title="Status"
        lead="zOS only talks to this site when you ask it to: for the update check, the message of the day, packages and the browser start page. The checks below run from your browser, right now."
      />
      <div className="mx-auto w-full max-w-[1240px] px-5 py-14 sm:px-8 md:py-20">
        <div className="grid gap-12 lg:grid-cols-12">
          <section className="lg:col-span-8" aria-labelledby="checks">
            <h2 id="checks" className="mb-6 font-display text-[28px] font-bold tracking-[-0.03em] md:text-[32px]">
              Live checks
            </h2>
            <StatusBoard probes={probes} />
            <p className="mt-4 max-w-[62ch] text-[14px] text-muted">
              Host checks only tell whether your browser got an answer.
            </p>
          </section>
          <section className="lg:col-span-4" aria-labelledby="release">
            <h2 id="release" className="mb-6 font-display text-[28px] font-bold tracking-[-0.03em] md:text-[32px]">
              This release
            </h2>
            <dl className="pix border border-line-strong bg-surface">
              {facts.map((f) => (
                <div key={f.k} className="border-b border-line px-5 py-4 last:border-b-0">
                  <dt className="text-[13px] text-muted">{f.k}</dt>
                  <dd className="mt-1 font-mono text-[14px]">{f.v}</dd>
                </div>
              ))}
            </dl>
            <Link href="/docs/changelog" className="mt-5 inline-block text-[15px] text-accent underline underline-offset-4">
              Read the changelog
            </Link>
          </section>
        </div>
      </div>
    </>
  );
}
