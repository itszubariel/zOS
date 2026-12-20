export const WELCOME = `Welcome to zOS!

This is a tiny hobby operating system written in Rust.
Everything you see - the window manager, the apps, the
filesystem - runs in a single freestanding kernel.

Try:
  * Drag windows by their title bars
  * Resize from the bottom-right corner
  * Open Terminal and type 'help'
  * Alt+Tab switches windows, Ctrl+S saves in Notes
`;

export const BUILTIN_BINS = ["cat", "counter", "echo", "hello", "ls", "segv", "spin", "wc", "zcalc"];

export class SimFs {
  files = new Map<string, string | null>();
  onChange: () => void = () => {};

  constructor() {
    for (const d of ["/", "/bin", "/etc", "/home", "/home/guest", "/home/guest/Music"]) this.files.set(d, null);
    this.files.set("/home/guest/welcome.txt", WELCOME);
    for (const n of ["chime", "scale", "alert"]) this.files.set(`/home/guest/Music/${n}.wav`, "RIFF....WAVEfmt ");
    for (const b of BUILTIN_BINS) this.files.set(`/bin/${b}`, `\u007fELF:${b}`);
  }

  resolve(cwd: string, p: string) {
    const parts = (p.startsWith("/") ? p : `${cwd}/${p}`).split("/");
    const out: string[] = [];
    for (const s of parts) {
      if (!s || s === ".") continue;
      if (s === "..") out.pop();
      else out.push(s);
    }
    return "/" + out.join("/");
  }

  exists(p: string) {
    return this.files.has(p);
  }

  isDir(p: string) {
    return this.files.get(p) === null;
  }

  read(p: string) {
    const v = this.files.get(p);
    return typeof v === "string" ? v : undefined;
  }

  parent(p: string) {
    const i = p.lastIndexOf("/");
    return i <= 0 ? "/" : p.slice(0, i);
  }

  write(p: string, data: string) {
    if (this.isDir(p) || !this.isDir(this.parent(p))) return false;
    this.files.set(p, data);
    this.onChange();
    return true;
  }

  mkdir(p: string) {
    if (this.exists(p) || !this.isDir(this.parent(p))) return false;
    this.files.set(p, null);
    this.onChange();
    return true;
  }

  ensureDir(p: string) {
    let cur = "";
    for (const s of p.split("/").filter(Boolean)) {
      cur += "/" + s;
      if (!this.exists(cur)) this.files.set(cur, null);
    }
  }

  remove(p: string) {
    if (!this.exists(p) || p === "/") return false;
    for (const k of [...this.files.keys()]) if (k === p || k.startsWith(p + "/")) this.files.delete(k);
    this.onChange();
    return true;
  }

  list(dir: string) {
    const prefix = dir === "/" ? "/" : dir + "/";
    const names: { name: string; dir: boolean; size: number }[] = [];
    for (const [k, v] of this.files) {
      if (k === dir || !k.startsWith(prefix) || k.slice(prefix.length).includes("/")) continue;
      names.push({ name: k.slice(prefix.length), dir: v === null, size: v ? v.length : 0 });
    }
    return names.sort((a, b) => Number(b.dir) - Number(a.dir) || a.name.localeCompare(b.name));
  }
}
