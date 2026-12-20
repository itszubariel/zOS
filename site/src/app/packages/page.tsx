import type { Metadata } from "next";
import { Badge } from "@/components/Badge";
import { Card } from "@/components/Card";
import { PageHero } from "@/components/PageHero";
import { Reveal } from "@/components/Reveal";
import { Scramble } from "@/components/Scramble";
import { TypeLine } from "@/components/TypeLine";
import { Container } from "@/components/Container";
import { packageIndex, totalSize } from "@/lib/packages";

export const metadata: Metadata = {
  title: "Packages",
  description: "Programs and files you can install into zOS with the pkg command.",
};

const kb = (n: number) => (n < 1024 ? `${n} B` : `${(n / 1024).toFixed(1)} KiB`);

export default function Packages() {
  const index = packageIndex();
  return (
    <>
    <PageHero
      eyebrow="pkg.zosrs.com"
      title="Packages"
      lead="Install these from inside zOS with the pkg command. Every file is checked against the SHA-256 below before it is written."
    >
      <div className="max-w-xl overflow-hidden rounded-md border border-line bg-surface/80">
        <p className="border-b border-line px-4 py-2.5 font-mono text-[12px] text-muted">zOS terminal</p>
        <TypeLine prompt="guest@zos ~ > " lines={["pkg list", `pkg install ${index.packages[0]?.name ?? "name"}`]} />
      </div>
    </PageHero>
    <Container className="py-12 md:py-16">

      {index.packages.length === 0 ? (
        <Card>
          <p className="text-muted">No packages are published yet.</p>
        </Card>
      ) : (
        <div className="grid gap-4 md:grid-cols-2">
          {index.packages.map((p, n) => (
            <Reveal key={p.name} delay={n * 90} className="h-full">
            <Card interactive className="h-full">
              <div className="flex flex-wrap items-center gap-2">
                <h2 className="font-mono text-[16px] font-semibold">{p.name}</h2>
                <Badge tone="accent">{p.version}</Badge>
                <Badge>{p.kind}</Badge>
              </div>
              <p className="mt-3 text-[15px] leading-relaxed text-muted">{p.desc}</p>
              <ul className="mt-4 space-y-2 border-t border-line pt-4">
                {p.files.map((f) => (
                  <li key={f.path} className="font-mono text-[12px] leading-relaxed text-muted">
                    <span className="text-fg">{f.dest}</span> · {kb(f.size)}
                    <br />
                    <span className="break-all">sha256 <Scramble text={f.sha256} /></span>
                  </li>
                ))}
              </ul>
              <p className="mt-4 font-mono text-[12px] text-muted">
                total {kb(totalSize(p))} · <span className="text-accent">pkg install {p.name}</span>
              </p>
            </Card>
            </Reveal>
          ))}
        </div>
      )}

      <p className="mt-10 max-w-2xl text-sm text-muted">
        The index is plain JSON at <a className="text-accent underline underline-offset-4" href="/pkg/index.json">/index.json</a>. Packages
        are not signed yet, only hashed, so install things from this index only.
      </p>
    </Container>
    </>
  );
}
