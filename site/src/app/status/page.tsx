import type { Metadata } from "next";
import { Badge } from "@/components/Badge";
import { PageHero } from "@/components/PageHero";
import { Container } from "@/components/Container";
import { Reveal } from "@/components/Reveal";
import { latestIso } from "@/lib/downloads";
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
  const rows = [
    { path: "/api/latest", what: "Latest version, asked by the zOS update check", now: `version ${site.version}` },
    { path: "/api/motd", what: "Message of the day, printed by the motd command", now: motdFor(new Date()) },
    { path: "/pkg/index.json", what: "Package index used by pkg", now: `${pkgs.packages.length} packages, updated ${pkgs.updated}` },
    { path: "/start", what: "Start page written for the zOS browser", now: "serves plain HTML" },
    { path: "/download/latest", what: "Redirect to the newest ISO", now: iso ? `v${iso.version}` : "no ISO published yet" },
  ];
  return (
    <>
    <PageHero eyebrow="status" title="What this site tells zOS." lead="zOS only talks to this site when you ask it to: for the update check, the message of the day, packages and the browser start page.">
      <div className="flex flex-wrap gap-2">
        <Badge tone="ok"><span className="relative inline-block size-1.5 rounded-full bg-ok"><span className="ping absolute inset-0 rounded-full bg-ok" /></span>site online</Badge>
        <Badge tone="accent">v{site.version}</Badge>
        <Badge tone={iso ? "ok" : "warn"}>{iso ? "ISO published" : "ISO not published"}</Badge>
      </div>
    </PageHero>
    <Container className="py-12 md:py-16">
      <div className="divide-y divide-line overflow-hidden rounded-md border border-line bg-surface">
        {rows.map((r, i) => (
          <Reveal key={r.path} from="left" delay={i * 90}>
          <div className="row-fx grid gap-1 px-5 py-4 md:grid-cols-[14rem_1fr_1fr] md:items-baseline md:gap-6">
            <a href={r.path} className="font-mono text-[13px] text-accent underline-offset-4 hover:underline">
              {r.path}
            </a>
            <p className="text-[15px] text-muted">{r.what}</p>
            <p className="font-mono text-[12.5px]">{r.now}</p>
          </div>
          </Reveal>
        ))}
      </div>
    </Container>
    </>
  );
}
