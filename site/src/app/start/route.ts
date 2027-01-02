import { motdFor } from "@/lib/motd";
import { site } from "@/lib/site";

export const revalidate = 3600;

export function GET() {
  const html = `<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>zOS start page</title>
</head>
<body style="background:#07080b;color:#e8ecf3;margin:24px">
<h1 style="color:#cfe3ff;font-size:40px;margin-bottom:4px">zOS</h1>
<p style="color:#8b93a7;margin-top:0">An operating system written in Rust. This page is built for the zOS browser.</p>
<table style="border:1px solid #323849;background:#0d0f14;width:100%">
<tr><td style="padding:12px;color:#8b93a7">Latest version</td><td style="padding:12px"><b style="color:#cfe3ff">${site.version}</b></td></tr>
<tr><td style="padding:12px;color:#8b93a7">Message of the day</td><td style="padding:12px;color:#cfe3ff">${motdFor(new Date())}</td></tr>
</table>
<h2 style="font-size:22px;color:#e8ecf3;margin-top:28px">Links</h2>
<ul>
<li><a href="${site.url}/docs/guide" style="color:#cfe3ff">Getting started</a></li>
<li><a href="${site.url}/docs/changelog" style="color:#cfe3ff">Changelog</a></li>
<li><a href="${site.url}/packages" style="color:#cfe3ff">Packages</a></li>
<li><a href="${site.repo}" style="color:#cfe3ff">Source code on GitHub</a></li>
<li><a href="https://example.com" style="color:#cfe3ff">example.com</a> <span style="color:#8b93a7">(a page that should always load)</span></li>
</ul>
<p style="color:#8b93a7;font-size:14px">The browser here has no JavaScript and only a slice of CSS, so this page keeps things simple.</p>
</body>
</html>
`;
  return new Response(html, {
    headers: { "content-type": "text/html; charset=utf-8", "cache-control": "public, max-age=600, s-maxage=600" },
  });
}
