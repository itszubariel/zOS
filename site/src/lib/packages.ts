import fs from "node:fs";
import path from "node:path";

export type PkgFile = { path: string; dest: string; size: number; sha256: string };
export type Pkg = { name: string; version: string; kind: string; desc: string; files: PkgFile[]; depends?: string[] };
export type PkgIndex = { format: number; updated: string; packages: Pkg[] };

export function packageIndex(): PkgIndex {
  return JSON.parse(fs.readFileSync(path.join(process.cwd(), "public", "pkg", "index.json"), "utf8"));
}

export const totalSize = (p: Pkg) => p.files.reduce((n, f) => n + f.size, 0);
