import fs from "node:fs";
import path from "node:path";

const site = process.cwd();
const root = path.resolve(site, "..");

if (!fs.existsSync(path.join(root, "Cargo.toml"))) {
  process.exit(0);
}

const read = (p) => fs.readFileSync(path.join(root, p), "utf8");
const write = (p, s) => {
  fs.mkdirSync(path.dirname(path.join(site, p)), { recursive: true });
  fs.writeFileSync(path.join(site, p), s);
};

const links = (s) =>
  s
    .replaceAll("](docs/ARCHITECTURE.md)", "](/docs/architecture)")
    .replaceAll("](CHANGELOG.md)", "](/docs/changelog)")
    .replaceAll("](CONTRIBUTING.md)", "](/docs/contributing)")
    .replaceAll("](docs/screenshots/", "](/screens/")
    .replaceAll("src=\"docs/screenshots/", "src=\"/screens/");

write("content/architecture.md", links(read("docs/ARCHITECTURE.md")));
write("content/contributing.md", links(read("CONTRIBUTING.md")));
write("content/changelog.md", links(read("CHANGELOG.md")));

const readme = read("README.md");
const from = readme.indexOf("## Prerequisites");
const to = readme.indexOf("## Layout");
write("content/guide.md", links("# Getting started\n\n" + readme.slice(from, to).replace(/^## /gm, "## ")));

const skip = new Set(["target", "vendor", "node_modules", ".git", "isodir", "site"]);
let lines = 0;
let files = 0;
const walk = (dir) => {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    if (skip.has(e.name)) continue;
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith(".rs")) {
      files++;
      lines += fs.readFileSync(p, "utf8").split("\n").length;
    }
  }
};
walk(root);

const cargo = read("Cargo.toml");
const version = /\[workspace\.package\][\s\S]*?version\s*=\s*"([^"]+)"/.exec(cargo)[1];
const members = /members\s*=\s*\[([^\]]*)\]/.exec(cargo)[1].split(",").filter((m) => m.trim()).length + 1;
const changelog = read("CHANGELOG.md");
const releases = (changelog.match(/^## \[/gm) || []).length;
const date = /^## \[[^\]]+\] - (\S+)/m.exec(changelog)[1];

write(
  "src/data/repo.json",
  JSON.stringify({ version, rustLines: lines, rustFiles: files, crates: members + 1, releases, date }, null, 2) + "\n",
);
