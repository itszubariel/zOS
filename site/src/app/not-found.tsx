import { Button } from "@/components/Button";
import { Container } from "@/components/Container";

export default function NotFound() {
  return (
    <Container className="py-28 text-center md:py-40">
      <p className="font-mono text-label text-accent">404</p>
      <h1 className="mt-3 text-4xl font-semibold tracking-[-0.02em]">Kernel panic: page not found.</h1>
      <p className="mx-auto mt-4 max-w-md text-muted">That page does not exist. It may have moved, or the address has a typo.</p>
      <div className="mt-8 flex justify-center gap-3">
        <Button href="/">Back home</Button>
        <Button href="/docs" variant="secondary">
          Docs
        </Button>
      </div>
    </Container>
  );
}
