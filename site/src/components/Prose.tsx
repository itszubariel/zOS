export function Prose({ html }: { html: string }) {
  return <div className="prose-zos" dangerouslySetInnerHTML={{ __html: html }} />;
}
