import { playNotes, tunes } from "./audio";
import type { SimFs } from "./fs";

export type Tone = "fg" | "dim" | "ok" | "bad" | "acc";

export type SimData = {
  version: string;
  released: string;
  motd: string;
};

export interface Ctx {
  out(text: string, tone?: Tone): void;
  sleep(ms: number): Promise<void>;
  cancelled(): boolean;
  fs: SimFs;
  cwd(): string;
  setCwd(p: string): void;
  data: SimData;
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
};

export const commandNames = [...Object.keys(commands), "neofetch", "run"];

export async function execute(c: Ctx, line: string) {
  const parts = line.trim().split(/\s+/).filter(Boolean);
  if (!parts.length) return;
  let [name, ...args] = parts;
  if (name === "neofetch") name = "zfetch";
  if (name === "run") [name, ...args] = args.length ? args : ["help"];
  const cmd = commands[name];
  if (!cmd) return c.out(`zsh: command not found: ${name}`, "bad");
  await cmd(c, args);
}
