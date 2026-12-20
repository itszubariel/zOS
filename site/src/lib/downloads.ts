import data from "@/data/downloads.json";
import { site } from "@/lib/site";

export type Iso = {
  version: string;
  date: string;
  file: string;
  size: number;
  sha256: string;
  url: string;
};

export const isos = data.releases as Iso[];

export function latestIso() {
  return isos[0] ?? null;
}

export function formatSize(bytes: number) {
  return `${(bytes / 1024 / 1024).toFixed(1)} MiB`;
}

export const notes = `${site.url}/docs/changelog`;
