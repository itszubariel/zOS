import { timingSafeEqual } from "node:crypto";
import { KEEP, configured, listKey, probes, redis, type Sample } from "@/lib/status";

export const dynamic = "force-dynamic";
export const maxDuration = 30;

function authorised(req: Request) {
  const secret = process.env.STATUS_SECRET;
  if (!secret) return false;
  const given = req.headers.get("authorization") ?? "";
  const want = `Bearer ${secret}`;
  const a = Buffer.from(given);
  const b = Buffer.from(want);
  return a.length === b.length && timingSafeEqual(a, b);
}

async function probe(url: string): Promise<Sample> {
  const t0 = Date.now();
  try {
    const r = await fetch(url, { cache: "no-store", redirect: "follow", signal: AbortSignal.timeout(8000), headers: { "user-agent": "zos-status" } });
    return { t: t0, ok: r.ok ? 1 : 0, ms: Date.now() - t0 };
  } catch {
    return { t: t0, ok: 0, ms: Date.now() - t0 };
  }
}

export async function POST(req: Request) {
  if (!authorised(req)) return Response.json({ error: "unauthorised" }, { status: 401 });
  if (!configured()) return Response.json({ error: "REDIS_URL is not set" }, { status: 503 });
  const samples = await Promise.all(probes.map(async (p) => [p.key, await probe(p.url)] as const));
  const db = await redis();
  const m = db.multi();
  for (const [k, s] of samples) {
    m.lPush(listKey(k), JSON.stringify(s));
    m.lTrim(listKey(k), 0, KEEP - 1);
  }
  await m.exec();
  return Response.json({ ok: true, checked: samples.length, up: samples.filter(([, s]) => s.ok === 1).length });
}
