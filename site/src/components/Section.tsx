import type { ReactNode } from "react";
import { Container } from "./Container";
import { Reveal } from "./Reveal";
import { Scramble } from "./Scramble";

export function Section({
  id,
  eyebrow,
  title,
  lead,
  children,
  className = "",
  tone = "accent",
}: {
  id?: string;
  eyebrow?: string;
  title?: string;
  lead?: ReactNode;
  children?: ReactNode;
  className?: string;
  tone?: "accent" | "pink" | "cyan" | "amber";
}) {
  return (
    <section id={id} className={`relative py-20 md:py-28 ${className}`}>
      {className.includes("border-t") && <div className="pixrule absolute inset-x-0 top-0" aria-hidden="true" />}
      <Container>
        {(eyebrow || title || lead) && (
          <Reveal className="mb-10 max-w-2xl md:mb-14">
            <header>
            {eyebrow && <p className={`eyebrow-bar mb-3 font-mono text-label font-medium ${{ accent: "text-accent", pink: "text-pink", cyan: "text-cyan", amber: "text-amber" }[tone]}`}>{eyebrow}</p>}
            {title && (
              <h2 className="text-[28px] font-semibold leading-[1.15] tracking-[-0.02em] md:text-[40px]"><Scramble text={title} /></h2>
            )}
            {lead && <p className="mt-4 text-lg leading-relaxed text-muted md:text-xl">{lead}</p>}
            </header>
          </Reveal>
        )}
        <Reveal delay={120}>{children}</Reveal>
      </Container>
    </section>
  );
}
