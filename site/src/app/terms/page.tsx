import type { Metadata } from "next";
import { Container } from "@/components/Container";
import { PageHero } from "@/components/PageHero";
import { ProseReveal } from "@/components/ProseReveal";

export const metadata: Metadata = {
  title: "Terms",
  description: "Terms for using the zOS website, software and packages.",
};

export default function Terms() {
  return (
    <>
    <PageHero eyebrow="legal" title="Terms" />
    <Container narrow className="py-12 md:py-16">
      <ProseReveal><div className="prose-zos">
                <p>Last updated 21 December 2026.</p>

        <h2>The software</h2>
        <p>
          zOS is open source under the <a href="https://github.com/itszubariel/ZOS/blob/boot/LICENSE">Apache License 2.0</a>. The license
          governs your use, copying and changes, and it says the software comes with no warranty.
        </p>
        <p>
          zOS is an experiment. It has only been run in QEMU, it writes to a disk image, and it can crash. Run it in a virtual machine,
          keep it away from disks that hold data you care about, and keep backups.
        </p>

        <h2>Packages</h2>
        <p>
          Packages on <code>pkg.zosrs.com</code> are small programs and files made for zOS and provided as they are. The index is
          signed and every file is checked against a SHA-256 hash on install. Only install packages from this index.
        </p>

        <h2>The website</h2>
        <p>
          The site and its documentation are provided for information. I try to keep them accurate, and the changelog lists what is
          known to be missing or untested, but I cannot promise they are complete or error-free. Links to other sites are not
          endorsements; their terms are their own.
        </p>

        <h2>Not related to IBM</h2>
        <p>zOS is unrelated to IBM or its z/OS mainframe operating system, and the name is a coincidence.</p>

        <h2>Changes</h2>
        <p>I may update these terms; the date at the top shows the latest version.</p>
      </div></ProseReveal>
    </Container>
    </>
  );
}
