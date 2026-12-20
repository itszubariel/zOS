import { NextResponse, type NextRequest } from "next/server";

const roots = ["zosrs.com", "localhost"];

function subdomain(host: string) {
  const bare = host.split(":")[0].toLowerCase();
  for (const r of roots) {
    if (bare.endsWith("." + r)) return bare.slice(0, -(r.length + 1));
  }
  return "";
}

export function proxy(req: NextRequest) {
  const sub = subdomain(req.headers.get("host") ?? "");
  const { pathname, search } = req.nextUrl;
  const url = req.nextUrl.clone();

  if (sub === "wiki") {
    url.pathname = pathname === "/" ? "/docs" : pathname.startsWith("/docs") ? pathname : `/docs${pathname}`;
    return NextResponse.rewrite(url);
  }
  if (sub === "dl") {
    url.pathname = pathname === "/" ? "/download" : pathname === "/latest" ? "/download/latest" : pathname;
    return NextResponse.rewrite(url);
  }
  if (sub === "pkg") {
    if (pathname === "/") url.pathname = "/packages";
    else if (!pathname.startsWith("/pkg/") && !pathname.startsWith("/_next")) url.pathname = `/pkg${pathname}`;
    url.search = search;
    return NextResponse.rewrite(url);
  }
  return NextResponse.next();
}

export const config = {
  matcher: ["/((?!_next/|screens/|favicon.ico|icon.svg).*)"],
};
