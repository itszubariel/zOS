import { latestIso, notes } from "@/lib/downloads";
import { site } from "@/lib/site";

export const dynamic = "force-static";

export function GET() {
  const iso = latestIso();
  const body = {
    name: "zOS",
    version: site.version,
    released: site.stats.date,
    notes,
    iso: iso ? { url: iso.url, sha256: iso.sha256, size: iso.size } : null,
  };
  return new Response(JSON.stringify(body) + "\n", {
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": "public, max-age=300, s-maxage=300",
      "access-control-allow-origin": "*",
    },
  });
}
