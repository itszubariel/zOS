import { playNotes, tunes } from "./audio";
import type { SimFs } from "./fs";

export type Tone = "fg" | "dim" | "ok" | "bad" | "acc";

export type SimPkg = {
  name: string;
  version: string;
  kind: string;
  desc: string;
  files: { path: string; dest: string; size: number; sha256: string }[];
};

export type SimData = {
  version: string;
  released: string;
  motd: string;
  pkgs: SimPkg[];
  cheatsheet: string;
};

export interface Ctx {
  out(text: string, tone?: Tone): void;
  sleep(ms: number): Promise<void>;
  cancelled(): boolean;
  fs: SimFs;
  cwd(): string;
  setCwd(p: string): void;
  data: SimData;
  installed: Map<string, string>;
  clear(): void;
  open(app: "notes" | "snake" | "terminal"): void;
  closeSelf(): void;
  setOs(t: "dark" | "light"): void;
  os(): "dark" | "light";
  ask(prompt: string, handler: (line: string) => string | null): void;
  history(): string[];
  uptime(): number;
}

type Cmd = (c: Ctx, a: string[]) => Promise<void> | void;

const ART = [
  "  _____  ____  _____ ",
  " |__  / / __ \\/ ___/ ",
  "   / / / / / /\\__ \\  ",
  "  / /_/ /_/ /___/ /  ",
  " /____/\\____//____/  ",
];

const kib = (n: number) => (n < 1024 ? `${n} B` : `${Math.floor(n / 1024)}.${Math.floor(((n % 1024) * 10) / 1024)} KiB`);

function primes(limit: number) {
  const comp = new Uint8Array(limit + 1);
  const out: number[] = [];
  for (let i = 2; i <= limit; i++) {
    if (comp[i]) continue;
    out.push(i);
    for (let j = i * i; j <= limit; j += i) comp[j] = 1;
  }
  return out;
}

function mandel() {
  const ramp = " .:-=+*#%@";
  const ONE = 4096;
  const rows: string[] = [];
  for (let py = 0; py < 24; py++) {
    let row = "";
    for (let px = 0; px < 72; px++) {
      const cr = Math.trunc((px * 3 * ONE) / 72) - 2 * ONE - ONE / 4;
      const ci = Math.trunc((py * 2 * ONE) / 24) - ONE;
      let zr = 0;
      let zi = 0;
      let n = 0;
      while (n < 40) {
        const r2 = Math.floor((zr * zr) / 4096);
        const i2 = Math.floor((zi * zi) / 4096);
        if (r2 + i2 > 4 * ONE) break;
        zi = Math.floor((2 * zr * zi) / 4096) + ci;
        zr = r2 - i2 + cr;
        n++;
      }
      row += ramp[n >= 40 ? 9 : Math.min(Math.floor((n * 9) / 40), 8)];
    }
    rows.push(row);
  }
  return rows;
}

const W = 32;
const H = 12;

function lifeStep(g: boolean[][]) {
  return g.map((row, y) =>
    row.map((alive, x) => {
      let c = 0;
      for (const dy of [H - 1, 0, 1]) for (const dx of [W - 1, 0, 1]) if ((dy || dx) && g[(y + dy) % H][(x + dx) % W]) c++;
      return (alive && (c === 2 || c === 3)) || (!alive && c === 3);
    }),
  );
}

function parseRedirect(args: string[]) {
  const i = args.findIndex((a) => a === ">" || a === ">>");
  if (i < 0) return { args, file: null as string | null, append: false };
  return { args: args.slice(0, i), file: args[i + 1] ?? null, append: args[i] === ">>" };
}

const commands: Record<string, Cmd> = {
  help(c) {
    const rows: [string, string][] = [
      ["ls cd pwd cat", "look around the filesystem"],
      ["mkdir touch rm", "create and delete"],
      ["echo hi > file", "write text to a file (>> appends)"],
      ["zfetch", "system information"],
      ["hello  ps  smptest", "user programs and the multi-core benchmark"],
      ["pkg <command>", "install programs and files (pkg list)"],
      ["update  motd", "ask zosrs.com for the latest version and a tip"],
      ["beep  play <file>", "make some noise"],
      ["theme dark|light", "switch this desktop's theme"],
      ["open notes|snake", "open an app"],
      ["clear  history", "tidy up"],
    ];
    c.out("zOS shell - built-in commands (a small simulation in your browser)", "fg");
    for (const [a, b] of rows) c.out(`  ${a.padEnd(22)}${b}`, "dim");
  },
  clear(c) {
    c.clear();
  },
  echo(c, a) {
    const r = parseRedirect(a);
    const text = r.args.join(" ");
    if (!r.file) return c.out(text);
    const p = c.fs.resolve(c.cwd(), r.file);
    const prev = r.append ? (c.fs.read(p) ?? "") : "";
    if (!c.fs.write(p, prev + text + "\n")) c.out(`echo: cannot write ${r.file}`, "bad");
  },
  pwd(c) {
    c.out(c.cwd());
  },
  cd(c, a) {
    const p = c.fs.resolve(c.cwd(), a[0] ?? "/home/guest");
    if (!c.fs.isDir(p)) return c.out(`cd: no such directory: ${a[0]}`, "bad");
    c.setCwd(p);
  },
  ls(c, a) {
    const p = c.fs.resolve(c.cwd(), a[0] ?? ".");
    if (!c.fs.exists(p)) return c.out(`ls: ${a[0]}: no such file or directory`, "bad");
    if (!c.fs.isDir(p)) return c.out(p.split("/").pop() ?? p);
    const items = c.fs.list(p);
    if (!items.length) return;
    c.out(items.map((i) => (i.dir ? i.name + "/" : i.name)).join("   "), "fg");
  },
  cat(c, a) {
    if (!a.length) return c.out("usage: cat <file>", "bad");
    for (const f of a) {
      const p = c.fs.resolve(c.cwd(), f);
      const d = c.fs.read(p);
      if (d === undefined) c.out(`cat: ${f}: cannot open`, "bad");
      else if (d.startsWith("\u007fELF")) c.out("(binary file)", "dim");
      else d.replace(/\n$/, "").split("\n").forEach((l) => c.out(l));
    }
  },
  mkdir(c, a) {
    for (const f of a) if (!c.fs.mkdir(c.fs.resolve(c.cwd(), f))) c.out(`mkdir: cannot create ${f}`, "bad");
  },
  touch(c, a) {
    for (const f of a) {
      const p = c.fs.resolve(c.cwd(), f);
      if (!c.fs.exists(p) && !c.fs.write(p, "")) c.out(`touch: cannot create ${f}`, "bad");
    }
  },
  rm(c, a) {
    for (const f of a) if (!c.fs.remove(c.fs.resolve(c.cwd(), f))) c.out(`rm: ${f}: no such file`, "bad");
  },
  whoami(c) {
    c.out("guest");
  },
  hostname(c) {
    c.out("zos");
  },
  uname(c) {
    c.out(`zOS ${c.data.version} x86_64 zkernel (Rust)`);
  },
  date(c) {
    c.out(new Date().toString().slice(0, 33));
  },
  uptime(c) {
    const s = c.uptime();
    c.out(`up ${Math.floor(s / 60)}m ${s % 60}s`);
  },
  history(c) {
    c.history().forEach((h, i) => c.out(`${String(i + 1).padStart(4)}  ${h}`, "dim"));
  },
  zfetch(c) {
    const s = c.uptime();
    const info: [string, string][] = [
      ["OS", `zOS ${c.data.version}`],
      ["Kernel", "zkernel x86_64 (Rust, no_std)"],
      ["Uptime", `${Math.floor(s / 60)}m ${s % 60}s`],
      ["Display", "1920x1080 framebuffer"],
      ["CPU", "QEMU Virtual CPU version 2.5+"],
      ["Memory", "44091 KiB heap / 255 MiB RAM"],
      ["Theme", c.os()],
      ["Shell", "zsh (zOS shell)"],
    ];
    c.out("");
    info.forEach(([k, v], i) => c.out(`${window.innerWidth < 640 ? "" : (ART[i] ?? "").padEnd(22) + "  "}${k.padEnd(8)}${v}`, i < 5 ? "acc" : "fg"));
    c.out(`${window.innerWidth < 640 ? "" : " ".repeat(24)}${"#".repeat(16)}`, "ok");
    c.out("");
  },
  hello(c) {
    c.out("hello from ring 3, pid 1");
  },
  ps(c) {
    c.out("no user processes", "dim");
  },
  cpus(c) {
    for (let i = 0; i < 4; i++) c.out(`cpu${i}  apic id ${i}  ${i === 0 ? "boot core" : "application processor"}`);
  },
  async smptest(c) {
    c.out("counting primes below 3000000 on 1 core...", "dim");
    await c.sleep(1000);
    if (c.cancelled()) return;
    c.out("counting again on 4 cores...", "dim");
    await c.sleep(400);
    if (c.cancelled()) return;
    c.out("primes below 3000000: 216816 (single core) / 216816 (summed over 4 cores)");
    c.out("1 core: 1588 ms   4 cores: 341 ms   speedup x4.65");
  },
  theme(c, a) {
    if (!a[0]) return c.out(`current: ${c.os()}   usage: theme dark|light`);
    if (a[0] === "dark" || a[0] === "light") c.setOs(a[0]);
    else c.out("usage: theme dark|light", "bad");
  },
  open(c, a) {
    const n = a[0];
    if (n === "notes" || n === "snake" || n === "terminal") c.open(n);
    else c.out("usage: open notes|snake|terminal", "bad");
  },
  exit(c) {
    c.closeSelf();
  },
  panic(c) {
    c.out("", "bad");
    c.out("*** KERNEL PANIC ***", "bad");
    c.out("user requested panic from the terminal", "bad");
    c.out("(just kidding: this is a web page, nothing broke)", "dim");
  },
  async update(c) {
    c.out("... asking https://zosrs.com/api/latest", "dim");
    await c.sleep(450);
    if (c.cancelled()) return;
    c.out(`this system : zOS ${c.data.version}`);
    c.out(`latest      : zOS ${c.data.version}  (released ${c.data.released})`);
    c.out("you are up to date", "ok");
  },
  async motd(c) {
    await c.sleep(300);
    if (c.cancelled()) return;
    c.out(c.data.motd, "ok");
  },
  beep(c, a) {
    const f = Math.min(4000, Math.max(50, Number(a[0]) || 880));
    const ms = Math.min(2000, Math.max(30, Number(a[1]) || 250));
    playNotes([[f, ms]]);
    c.out(`beep ${f} Hz, ${ms} ms`, "dim");
  },
  play(c, a) {
    if (!a[0]) return c.out("usage: play <file.wav>", "bad");
    const p = c.fs.resolve(c.cwd(), a[0]);
    const name = p.split("/").pop() ?? "";
    if (!c.fs.exists(p) || !tunes[name]) return c.out(`play: cannot play ${a[0]}`, "bad");
    playNotes(tunes[name]);
    c.out(`playing ${name}`, "dim");
  },
  primes(c, a) {
    if (!c.fs.exists("/bin/primes")) return notFound(c, "primes");
    const limit = a[0] === undefined ? 100 : Number(a[0]);
    if (!Number.isInteger(limit) || limit < 2 || limit > 5000000) return c.out("usage: primes [limit 2..5000000]");
    const list = primes(limit);
    if (limit <= 2000) for (let i = 0; i < list.length; i += 12) c.out(list.slice(i, i + 12).map((n) => String(n).padStart(5)).join(""));
    c.out(`${list.length} primes up to ${limit}`);
  },
  mandel(c) {
    if (!c.fs.exists("/bin/mandel")) return notFound(c, "mandel");
    mandel().forEach((r) => c.out(r));
  },
  async life(c, a) {
    if (!c.fs.exists("/bin/life")) return notFound(c, "life");
    const gens = Math.min(24, Math.max(1, Number(a[0]) || 6));
    let g = Array.from({ length: H }, () => Array<boolean>(W).fill(false));
    for (const [x, y] of [[1, 0], [2, 1], [0, 2], [1, 2], [2, 2], [12, 5], [13, 5], [14, 5], [20, 8], [21, 8], [20, 9], [21, 9]]) g[y][x] = true;
    for (let n = 0; n < gens; n++) {
      c.out(`generation ${n}`, "dim");
      g.forEach((r) => c.out(r.map((x) => (x ? "#" : ".")).join("")));
      g = lifeStep(g);
      await c.sleep(220);
      if (c.cancelled()) return;
    }
  },
  guess(c) {
    if (!c.fs.exists("/bin/guess")) return notFound(c, "guess");
    const secret = 1 + Math.floor(Math.random() * 100);
    let turn = 1;
    c.out("I am thinking of a number from 1 to 100. You have 7 tries.");
    c.ask("guess 1> ", (line) => {
      const g = Number.parseInt(line.trim(), 10);
      if (Number.isNaN(g)) {
        c.out("a number, please");
        return `guess ${turn}> `;
      }
      if (g === secret) {
        c.out(`yes! it was ${secret} and you needed ${turn} tries`, "ok");
        return null;
      }
      c.out(g < secret ? "higher" : "lower");
      if (turn === 7) {
        c.out(`out of tries, it was ${secret}`);
        return null;
      }
      turn++;
      return `guess ${turn}> `;
    });
  },
  rev(c, a) {
    if (!c.fs.exists("/bin/rev")) return notFound(c, "rev");
    if (a[0]) {
      const d = c.fs.read(c.fs.resolve(c.cwd(), a[0]));
      if (d === undefined) return c.out(`rev: ${a[0]}: cannot open`, "bad");
      return d.replace(/\n$/, "").split("\n").forEach((l) => c.out([...l].reverse().join("")));
    }
    c.out("type lines, empty line to stop", "dim");
    c.ask("", (line) => {
      if (!line) return null;
      c.out([...line].reverse().join(""));
      return "";
    });
  },
  grep(c, a) {
    if (!c.fs.exists("/bin/grep")) return notFound(c, "grep");
    let ic = false;
    let num = false;
    const rest: string[] = [];
    for (const x of a) {
      if (x === "-i") ic = true;
      else if (x === "-n") num = true;
      else rest.push(x);
    }
    if (rest.length < 2) return c.out("usage: grep [-i] [-n] <text> <file...>");
    const [pat, ...files] = rest;
    const needle = ic ? pat.toLowerCase() : pat;
    for (const f of files) {
      const d = c.fs.read(c.fs.resolve(c.cwd(), f));
      if (d === undefined) return c.out(`grep: ${f}: cannot open`, "bad");
      d.split("\n").forEach((line, i) => {
        if ((ic ? line.toLowerCase() : line).includes(needle) && !(i === d.split("\n").length - 1 && !line)) {
          const pre = (files.length > 1 ? `${f}:` : "") + (num ? `${i + 1}:` : "");
          c.out(pre + line);
        }
      });
    }
  },
  async pkg(c, a) {
    const sub = a[0] ?? "help";
    const rest = a.slice(1);
    const { pkgs } = c.data;
    if (sub === "help") {
      c.out("pkg - install programs and files from the zOS package index", "fg");
      for (const [x, y] of [
        ["pkg list", "everything in the index"],
        ["pkg search <word>", "find a package"],
        ["pkg info <name>", "what a package contains"],
        ["pkg install <name>...", "download, verify (SHA-256) and install"],
        ["pkg remove <name>...", "delete what a package installed"],
        ["pkg installed", "what is installed here"],
      ]) c.out(`  ${x.padEnd(24)}${y}`, "dim");
      return;
    }
    if (sub === "repo") return c.out("https://pkg.zosrs.com");
    if (sub === "installed") {
      if (!c.installed.size) return c.out("nothing installed with pkg", "dim");
      for (const [n, v] of c.installed) c.out(`${n.padEnd(14)}${v}`);
      return;
    }
    if (sub === "remove" || sub === "rm") {
      for (const n of rest) {
        const p = pkgs.find((x) => x.name === n);
        if (!p || !c.installed.has(n)) {
          c.out(`pkg: ${n} is not installed`, "bad");
          continue;
        }
        p.files.forEach((f) => c.fs.remove(f.dest));
        c.installed.delete(n);
        c.out(`removed ${n} ${p.version} (${p.files.length} files)`, "ok");
      }
      return;
    }
    c.out("... reading https://pkg.zosrs.com/index.json", "dim");
    await c.sleep(350);
    if (c.cancelled()) return;
    if (sub === "list" || sub === "ls" || sub === "search") {
      const q = rest[0]?.toLowerCase();
      let shown = 0;
      for (const p of pkgs) {
        if (q && !p.name.includes(q) && !p.desc.toLowerCase().includes(q)) continue;
        shown++;
        const total = p.files.reduce((n, f) => n + f.size, 0);
        const mark = c.installed.get(p.name) === p.version ? "  [installed]" : "";
        c.out(`${p.name.padEnd(12)} ${p.version.padEnd(7)} ${kib(total).padStart(10)}  ${p.desc}${mark}`);
      }
      c.out(shown ? `${shown} package(s). Install one with: pkg install <name>` : "no packages match", "dim");
      return;
    }
    if (sub === "info") {
      for (const n of rest) {
        const p = pkgs.find((x) => x.name === n);
        if (!p) {
          c.out(`pkg: no package called ${n}`, "bad");
          continue;
        }
        c.out(`${p.name} ${p.version}  (${p.kind})`, "acc");
        c.out(p.desc);
        p.files.forEach((f) => c.out(`  ${f.dest}  ${kib(f.size)}  sha256 ${f.sha256}`, "dim"));
      }
      return;
    }
    if (sub === "install" || sub === "add") {
      if (!rest.length) return c.out("usage: pkg install <name>...", "bad");
      for (const n of rest) {
        const p = pkgs.find((x) => x.name === n);
        if (!p) {
          c.out(`pkg: no package called ${n}`, "bad");
          continue;
        }
        c.out(`installing ${p.name} ${p.version} (${p.files.length} file(s))`, "acc");
        for (const f of p.files) {
          c.out(`... ${f.path}`, "dim");
          await c.sleep(260);
          if (c.cancelled()) return;
          c.out(`    sha256 ok  ${kib(f.size)}`, "ok");
        }
        for (const f of p.files) {
          c.fs.ensureDir(c.fs.parent(f.dest));
          const body = f.dest.startsWith("/bin/") ? `\u007fELF:${p.name}` : f.dest.endsWith("cheatsheet.txt") ? c.data.cheatsheet : "RIFF....WAVEfmt ";
          c.fs.write(f.dest, body);
        }
        c.installed.set(p.name, p.version);
        c.out(`installed ${p.name} ${p.version}: ${p.files.map((f) => f.dest).join(" ")}`, "ok");
        if (p.kind === "program") c.out(`run it by typing its name: ${p.name}`, "dim");
      }
      return;
    }
    c.out(`pkg: unknown command "${sub}"`, "bad");
  },
};

function notFound(c: Ctx, name: string) {
  c.out(`zsh: command not found: ${name}`, "bad");
  c.out("(it is in the package index: pkg install " + name + ")", "dim");
}

export const commandNames = [...Object.keys(commands), "neofetch", "run"];

const optional = ["primes", "mandel", "life", "guess", "rev", "grep"];

export async function execute(c: Ctx, line: string) {
  const parts = line.trim().split(/\s+/).filter(Boolean);
  if (!parts.length) return;
  let [name, ...args] = parts;
  if (name === "neofetch") name = "zfetch";
  if (name === "run") [name, ...args] = args.length ? args : ["help"];
  const cmd = commands[name];
  if (!cmd) return c.out(`zsh: command not found: ${name}`, "bad");
  if (optional.includes(name) && !c.fs.exists(`/bin/${name}`)) return notFound(c, name);
  await cmd(c, args);
}
