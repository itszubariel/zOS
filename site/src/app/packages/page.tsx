import type { Metadata } from "next";
import { PageHero } from "@/components/PageHero";
import { PackageBrowser } from "@/components/packages/PackageBrowser";
import { packageIndex, totalSize } from "@/lib/packages";

export const metadata: Metadata = {
  title: "Packages",
  description: "Programs and files you can install into zOS with the pkg command.",
};

export default function Packages() {
  const index = packageIndex();
  const views = index.packages.map((p) => ({
    name: p.name,
    version: p.version,
    kind: p.kind,
    desc: p.desc,
    size: totalSize(p),
    files: p.files.length,
    depends: p.depends ?? [],
    dest: p.files.map((f) => f.dest),
  }));
  return (
    <>
      <PageHero
        addr="0x2000"
        eyebrow="/packages"
        title="Packages"
        lead="Programs and files you install from inside zOS with the pkg command. Each one is checked before it is written."
      />
      <div className="mx-auto w-full max-w-[1240px] px-5 py-12 sm:px-8 md:py-20">
        {views.length === 0 ? (
          <p className="zx-panel p-6 text-muted">No packages are published yet.</p>
        ) : (
          <PackageBrowser packages={views} />
        )}

        <section className="mt-20 grid gap-8 border-t border-line pt-12 lg:grid-cols-12" aria-labelledby="trust">
          <h2 id="trust" className="font-display text-3xl font-extrabold tracking-[-0.035em] lg:col-span-4">
            How packages are verified
          </h2>
          <div className="space-y-4 text-[16px] leading-relaxed text-muted lg:col-span-7 lg:col-start-6">
            <p>
              The index is plain JSON at{" "}
              <a className="text-accent underline underline-offset-4" href="/pkg/index.json">
                /pkg/index.json
              </a>
              , signed with Ed25519. The signature is in{" "}
              <a className="text-accent underline underline-offset-4" href="/pkg/index.json.sig">
                /pkg/index.json.sig
              </a>{" "}
              and zOS checks it against the public key built into the system.
            </p>
            <p>
              The index lists a SHA-256 for every file, so a changed index fails the signature and a changed file fails its hash. Either way it is refused.
            </p>
            <p className="font-mono text-[13px]">Index updated {index.updated}, format {index.format}.</p>
          </div>
        </section>
      </div>
    </>
  );
}
