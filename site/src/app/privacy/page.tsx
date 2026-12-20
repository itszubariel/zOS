import type { Metadata } from "next";
import { Container } from "@/components/Container";
import { PageHero } from "@/components/PageHero";
import { ProseReveal } from "@/components/ProseReveal";

export const metadata: Metadata = {
  title: "Privacy",
  description: "What zosrs.com and the zOS network features collect, which is very little.",
};

export default function Privacy() {
  return (
    <>
    <PageHero eyebrow="legal" title="Privacy" />
    <Container narrow className="py-12 md:py-16">
      <ProseReveal><div className="prose-zos">
                <p>Last updated 21 December 2026. zOS is a hobby project run by one person, and this page says in plain words what that means for your data.</p>

        <h2>The website</h2>
        <ul>
          <li>No accounts, no sign-up, no cookies, no ads and no analytics or tracking scripts.</li>
          <li>Your choice of light or dark theme is stored in your own browser (localStorage) and never sent anywhere.</li>
          <li>The site is hosted on Vercel. Like any web host, it keeps standard request logs (IP address, user agent, the page requested, the time) for operating and securing the service. I do not use them to identify visitors.</li>
        </ul>

        <h2>The operating system</h2>
        <p>zOS itself does not phone home. It only contacts zosrs.com when you or a feature you use asks it to:</p>
        <ul>
          <li>the update check and the message of the day (<code>/api/latest</code>, <code>/api/motd</code>);</li>
          <li>the <code>pkg</code> command, which downloads the package index and the packages you install;</li>
          <li>the browser start page (<code>/start</code>).</li>
        </ul>
        <p>These are ordinary HTTPS requests. They carry your IP address and a user agent that names zOS and its version. There is no installation ID, no account and no hardware information in them.</p>

        <h2>Downloads</h2>
        <p>ISO files are hosted on GitHub. GitHub has its own privacy policy that applies to those downloads and to the source repository.</p>

        <h2>Contact</h2>
        <p>Questions about this page: see <a href="/contact">Contact</a>.</p>
      </div></ProseReveal>
    </Container>
    </>
  );
}
