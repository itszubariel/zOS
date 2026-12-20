import { latestIso } from "@/lib/downloads";

export const dynamic = "force-static";

export function GET(req: Request) {
  const iso = latestIso();
  return Response.redirect(iso ? iso.url : new URL("/download", req.url).toString(), 302);
}
