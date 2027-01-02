import { DAYS, KEEP, configured, listKey, probes, redis, type Sample } from "@/lib/status";

export const dynamic = "force-dynamic";

const DAY = 86_400_000;

export async function GET() {
  const headers = { "cache-control": "public, max-age=30, s-maxage=60", "content-type": "application/json" };
  if (!configured()) return new Response(JSON.stringify({ configured: false }), { headers });
  try {
    const db = await redis();
    const now = Date.now();
    const startDay = Math.floor(now / DAY) * DAY - (DAYS - 1) * DAY;
    const out: Record<string, { days: { up: number; total: number }[]; up: number; total: number; since: number | null; last: Sample | null }> = {};
    for (const p of probes) {
      const raw = await db.lRange(listKey(p.key), 0, KEEP - 1);
      const days = Array.from({ length: DAYS }, () => ({ up: 0, total: 0 }));
      let up = 0;
      let total = 0;
      let since: number | null = null;
      let last: Sample | null = null;
      raw.forEach((line, i) => {
        let s: Sample;
        try {
          s = JSON.parse(line) as Sample;
        } catch {
          return;
        }
        if (i === 0) last = s;
        if (since === null || s.t < since) since = s.t;
        const d = Math.floor((s.t - startDay) / DAY);
        if (d < 0 || d >= DAYS) return;
        days[d].total++;
        total++;
        if (s.ok === 1) {
          days[d].up++;
          up++;
        }
      });
      out[p.key] = { days, up, total, since, last };
    }
    return new Response(JSON.stringify({ configured: true, start: startDay, days: DAYS, probes: out }), { headers });
  } catch {
    return new Response(JSON.stringify({ configured: true, error: true }), { status: 502, headers });
  }
}
