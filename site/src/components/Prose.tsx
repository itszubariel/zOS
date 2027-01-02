export function Prose({ html, className = "" }: { html: string; className?: string }) {
  return <div className={`prose-zos ${className}`} dangerouslySetInnerHTML={{ __html: html }} />;
}
