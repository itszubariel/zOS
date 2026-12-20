import type { Metadata } from "next";
import { Badge } from "@/components/Badge";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { CopyButton } from "@/components/CopyButton";
import { Section } from "@/components/Section";
import { PageHero } from "@/components/PageHero";
import { TypeLine } from "@/components/TypeLine";
import { Container } from "@/components/Container";
import { Reveal } from "@/components/Reveal";
import { formatSize, isos } from "@/lib/downloads";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Download",
  description: "Get a zOS ISO, verify its checksum and boot it in QEMU.",
};

const run = "qemu-system-x86_64 -cdrom zos.iso -m 256 -nic user,model=e1000";

export default function Download() {
  const latest = isos[0];
  return (
    <>
      <PageHero eyebrow="dl.zosrs.com" title="Download zOS" lead={`The current version is ${site.version}. zOS runs in QEMU on x86_64.`} />
      <Container className="py-12 md:py-16">
        {latest ? (
          <div className="space-y-4">
            {isos.map((r, i) => (
              <Card key={r.version} className="grid gap-5 md:grid-cols-[1fr_auto] md:items-center">
                <div>
                  <div className="flex flex-wrap items-center gap-2">
                    <h2 className="font-mono text-lg font-semibold">zOS {r.version}</h2>
                    {i === 0 && <Badge tone="ok">latest</Badge>}
                  </div>
                  <p className="mt-1 text-sm text-muted">
                    {r.date} · {formatSize(r.size)}
                  </p>
                  <p className="mt-3 break-all font-mono text-[12px] text-muted">sha256 {r.sha256}</p>
                </div>
                <Button href={r.url}>Download ISO</Button>
              </Card>
            ))}
          </div>
        ) : (
          <Reveal><Card className="border-warn/40">
            <div className="flex flex-wrap items-center gap-2">
              <Badge tone="warn">not published yet</Badge>
            </div>
            <h2 className="mt-3 text-xl font-semibold">Prebuilt ISOs are coming.</h2>
            <p className="mt-2 max-w-2xl text-muted">
              Until they are published here, building it yourself takes a few commands and gives you exactly the code in the
              repository. This page will list each version with its size and SHA-256 checksum.
            </p>
            <div className="mt-5">
              <Button href="/docs/guide">Build it yourself</Button>
            </div>
          </Card></Reveal>
        )}
      </Container>

      <Section eyebrow="boot it" title="Run it in QEMU." className="border-t border-line pt-16 md:pt-20">
        <div className="grid gap-6 lg:grid-cols-2">
          <div className="overflow-hidden rounded-md border border-line bg-surface">
            <div className="flex items-center justify-between border-b border-line px-4 py-2.5">
              <p className="font-mono text-[12px] text-muted">shell</p>
              <CopyButton text={run} />
            </div>
            <TypeLine lines={[run]} />
          </div>
          <Card interactive>
            <h3 className="font-mono text-[15px] font-semibold">Check the download</h3>
            <p className="mt-2 text-[15px] leading-relaxed text-muted">
              Compare the checksum with the one listed here before you boot an image you did not build.
            </p>
            <pre className="mt-4 overflow-x-auto rounded-sm border border-line bg-canvas p-4 font-mono text-[13px]">
              <code>sha256sum zos.iso</code>
            </pre>
          </Card>
        </div>
        <p className="mt-8 max-w-2xl text-sm text-muted">
          zOS has only been run in QEMU. It reads and writes a disk image, so keep it away from real disks. Add
          <code className="mx-1 rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[12px] text-fg">-enable-kvm -cpu host</code>
          for speed, and <code className="mx-1 rounded-sm border border-line bg-raised px-1.5 py-0.5 font-mono text-[12px] text-fg">-smp 4</code> to try the extra cores.
        </p>
      </Section>
    </>
  );
}
