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
<body style="background:#0a0b0f;color:#eceef4;margin:24px">
<h1 style="color:#8f9bff;font-size:32px">zOS</h1>
<p style="color:#9ba1b3">An operating system written in Rust. This page is built for the zOS browser.</p>
<p>Latest version: <b>${site.version}</b></p>
<p style="color:#7ee2a8">${motdFor(new Date())}</p>
<h2 style="font-size:20px">Links</h2>
<ul>
<li><a href="${site.url}/docs/guide">Getting started</a></li>
<li><a href="${site.url}/docs/changelog">Changelog</a></li>
<li><a href="${site.url}/packages">Packages</a></li>
<li><a href="${site.repo}">Source code on GitHub</a></li>
<li><a href="https://example.com">example.com</a> (a page that should always load)</li>
</ul>
<p style="color:#9ba1b3;font-size:14px">The browser here has no JavaScript and only a slice of CSS, so this page keeps things simple.</p>
</body>
</html>
`;
  return new Response(html, {
    headers: { "content-type": "text/html; charset=utf-8", "cache-control": "public, max-age=600, s-maxage=600" },
  });
}
