import type { MetadataRoute } from "next";
import { docs } from "@/lib/content";
import { site } from "@/lib/site";

export default function sitemap(): MetadataRoute.Sitemap {
  const pages = ["", "/download", "/docs", "/packages", "/status", "/contact", "/privacy", "/terms"];
  return [...pages, ...docs.map((d) => `/docs/${d.slug}`)].map((p) => ({ url: `${site.url}${p}` }));
}
