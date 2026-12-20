import type { Metadata } from "next";
import { Button } from "@/components/Button";
import { Card } from "@/components/Card";
import { PageHero } from "@/components/PageHero";
import { Container } from "@/components/Container";
import { Reveal } from "@/components/Reveal";
import { site } from "@/lib/site";

export const metadata: Metadata = {
  title: "Contact",
  description: "How to reach the zOS project: issues, discussions and security reports.",
};

export default function Contact() {
  return (
    <>
    <PageHero eyebrow="contact" title="Get in touch." lead="zOS lives on GitHub, so that is where questions, bugs and ideas go." />
    <Container className="py-12 md:py-16">
      <div className="grid gap-4 md:grid-cols-3">
        <Reveal delay={0} className="h-full">
        <Card interactive className="h-full">
          <h2 className="font-mono text-[15px] font-semibold">Bugs and ideas</h2>
          <p className="mt-2 text-[15px] leading-relaxed text-muted">
            Open an issue. Say which version you ran, what you did and what you expected, and include the QEMU command if you have it.
          </p>
          <div className="mt-5">
            <Button href={`${site.repo}/issues/new`} variant="secondary" size="sm">
              New issue
            </Button>
          </div>
        </Card>
        </Reveal>
        <Reveal delay={110} className="h-full">
        <Card interactive className="h-full">
          <h2 className="font-mono text-[15px] font-semibold">Contributing</h2>
          <p className="mt-2 text-[15px] leading-relaxed text-muted">
            Changes are welcome. The contributing guide covers building, testing in QEMU and how commits are written.
          </p>
          <div className="mt-5">
            <Button href="/docs/contributing" variant="secondary" size="sm">
              Read the guide
            </Button>
          </div>
        </Card>
        </Reveal>
        <Reveal delay={220} className="h-full">
        <Card interactive className="h-full">
          <h2 className="font-mono text-[15px] font-semibold">Security</h2>
          <p className="mt-2 text-[15px] leading-relaxed text-muted">
            If you find a security problem, open an issue that says you have one and leave the details out. I will arrange a private way to receive them.
          </p>
          <div className="mt-5">
            <Button href={`${site.repo}/issues`} variant="secondary" size="sm">
              Issues
            </Button>
          </div>
        </Card>
        </Reveal>
      </div>
    </Container>
    </>
  );
}
