import type { Metadata } from "next";
import Link from "next/link";
import { PageHero } from "@/components/PageHero";
import { CopyBtn, CopyLine } from "@/components/download/CopyLine";
import { formatSize, isos } from "@/lib/downloads";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Download",
  description: "Get a zOS ISO, verify its checksum and boot it in QEMU.",
};

export default function Download() {
  const latest = isos[0];
  const older = isos.slice(1);
  const run = latest ? `qemu-system-x86_64 -cdrom ${latest.file} -m 256 -smp 4 -nic user,model=e1000` : "";
  const check = latest ? `echo "${latest.sha256}  ${latest.file}" | sha256sum -c` : "";

  return (
    <>
      <PageHero
        addr="0x1000"
        eyebrow="/download"
        title="Download zOS"
        lead="A bootable ISO for x86_64. Run it in QEMU, check the checksum first, and keep it away from real disks."
      />
      <div className="mx-auto w-full max-w-[1240px] px-5 py-12 sm:px-8 md:py-20">
        {latest ? (
          <section aria-labelledby="latest" className="zx-panel relative overflow-hidden">
            <div className="grid lg:grid-cols-12">
              <div className="border-b border-line p-6 sm:p-10 lg:col-span-6 lg:border-b-0 lg:border-r">
                <p className="font-mono text-[13px] text-ok">Latest release</p>
                <h2 id="latest" className="font-display mt-3 text-[clamp(3.5rem,9vw,7rem)] font-extrabold leading-[0.9] tracking-[-0.045em]">
                  v{latest.version}
                </h2>
                <dl className="mt-8 grid max-w-sm grid-cols-2 gap-y-3 text-[15px]">
                  <dt className="text-muted">Released</dt>
                  <dd className="font-mono">{latest.date}</dd>
                  <dt className="text-muted">Size</dt>
                  <dd className="font-mono">{formatSize(latest.size)}</dd>
                  <dt className="text-muted">File</dt>
                  <dd className="break-all font-mono">{latest.file}</dd>
                  <dt className="text-muted">Platform</dt>
                  <dd className="font-mono">x86_64</dd>
                </dl>
                <div className="mt-9 flex flex-wrap gap-3">
                  <a href={latest.url} className="zx-btn pix" download>
                    Download the ISO
                  </a>
                  <Link href="/docs/changelog" className="zx-btn-ghost">
                    Release notes
                  </Link>
                </div>
              </div>
              <div className="space-y-5 p-6 sm:p-10 lg:col-span-6">
                <div>
                  <div className="mb-2 flex items-center justify-between gap-3">
                    <h3 className="font-display text-xl font-bold tracking-[-0.02em]">SHA-256</h3>
                    <CopyBtn text={latest.sha256} />
                  </div>
                  <p className="zx-code break-all p-3 font-mono">{latest.sha256}</p>
                </div>
                <div>
                  <h3 className="font-display mb-2 text-xl font-bold tracking-[-0.02em]">Check it</h3>
                  <CopyLine text={check} wrap />
                  <p className="mt-2 text-[14px] text-muted">Prints the file name and OK when the download matches.</p>
                </div>
                <div>
                  <h3 className="font-display mb-2 text-xl font-bold tracking-[-0.02em]">Run it in QEMU</h3>
                  <CopyLine text={run} wrap />
                  <p className="mt-2 text-[14px] text-muted">
                    256 MiB of memory, 4 cores, an e1000 network card. Add <code className="font-mono text-fg">-enable-kvm -cpu host</code> for speed.
                  </p>
                </div>
              </div>
            </div>
          </section>
        ) : (
          <section className="zx-panel p-6 sm:p-10">
            <h2 className="font-display text-3xl font-extrabold tracking-[-0.03em]">Prebuilt ISOs are not published yet.</h2>
            <p className="mt-3 max-w-[56ch] text-muted">Building it yourself gives you exactly the code in the repository.</p>
            <Link href="/docs/guide" className="zx-btn pix mt-6">
              Build it yourself
            </Link>
          </section>
        )}

        <div className="mt-16 grid gap-12 lg:grid-cols-12">
          <section className="lg:col-span-7" aria-labelledby="earlier">
            <h2 id="earlier" className="font-display text-3xl font-extrabold tracking-[-0.035em]">
              Earlier releases
            </h2>
            {older.length > 0 ? (
              <ul className="mt-6 border border-line">
                {older.map((r) => (
                  <li key={r.version} className="flex flex-wrap items-center gap-x-5 gap-y-1 border-b border-line px-4 py-3 last:border-b-0 hover:bg-surface">
                    <span className="font-display w-20 text-lg font-bold tracking-[-0.02em]">v{r.version}</span>
                    <span className="font-mono text-[13px] text-muted">{r.date}</span>
                    <span className="font-mono text-[13px] text-muted">{formatSize(r.size)}</span>
                    <span className="ml-auto flex items-center gap-2">
                      <CopyBtn text={r.sha256} label="Copy sha256" />
                      <a href={r.url} className="zx-copy inline-flex items-center hover:text-accent">
                        Download
                      </a>
                    </span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-4 text-muted">This is the first published release.</p>
            )}
          </section>

          <div className="space-y-5 lg:col-span-5">
            <section className="zx-panel p-6">
              <h2 className="font-display text-2xl font-bold tracking-[-0.03em]">Build it from source</h2>
              <p className="mt-2 text-[15px] leading-relaxed text-muted">
                The guide covers the toolchain and the make targets that produce the same ISO from the repository.
              </p>
              <Link href="/docs/guide" className="zx-btn-ghost mt-5">
                Read the guide
              </Link>
            </section>
            <section className="border border-amber/60 bg-surface p-6" aria-labelledby="careful">
              <h2 id="careful" className="font-display text-2xl font-bold tracking-[-0.03em]">Keep it in QEMU</h2>
              <p className="mt-2 text-[15px] leading-relaxed text-muted">
                zOS has only ever been run in QEMU. It reads and writes disks, so do not boot it on hardware with data you care about.
                Source and issues live on{" "}
                <a className="text-accent underline underline-offset-4" href={site.repo}>
                  GitHub
                </a>
                .
              </p>
            </section>
          </div>
        </div>
      </div>
    </>
  );
}
