import { motdFor } from "@/lib/motd";

export const revalidate = 3600;

export function GET() {
  return new Response(motdFor(new Date()) + "\n", {
    headers: {
      "content-type": "text/plain; charset=utf-8",
      "cache-control": "public, max-age=600, s-maxage=600",
      "access-control-allow-origin": "*",
    },
  });
}
