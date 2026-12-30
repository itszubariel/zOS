<h1 align="center">zOS</h1>

<p align="center"><b>A from-scratch x86_64 OS in Rust: kernel, network stack, window manager, apps and a browser.</b></p>

<p align="center"><a href="https://github.com/itszubariel/ZOS/actions/workflows/ci.yml"><img src="https://github.com/itszubariel/ZOS/actions/workflows/ci.yml/badge.svg" alt="ci"></a></p>

```
  _____  ____  _____
 |__  / / __ \/ ___/
   / / / / / /\__ \
  / /_/ /_/ /___/ /
 /____/\____//____/
```

No libc, no `std`, no borrowed kernel: it starts at the first instruction GRUB hands over, then brings up its own
memory manager, drivers, filesystem, TCP/IP and TLS stack, a KDE-style desktop, a handful of apps and a tiny web browser,
all in one freestanding kernel image.

> zOS is a one-person project that grew up a bit. It runs happily in QEMU; real hardware is a work in progress.

<p align="center"><img src="docs/screenshots/desk.png" alt="the zOS desktop" width="49%"> <img src="docs/screenshots/term.png" alt="the terminal running a ring-3 program and the multi-core benchmark" width="49%"></p>
<p align="center"><img src="docs/screenshots/launch.png" alt="the launcher and Settings" width="49%"> <img src="docs/screenshots/settings.png" alt="Settings with the hardware summary" width="49%"></p>

### What's inside

- **Desktop:** software-rendered, native-resolution compositor with a KDE-style panel, virtual desktops,
  window snapping, an Alt+Space launcher, and dark/light modes.
- **Apps:** Terminal, Files, Notes, Viewer, Calculator, Clock and calendar, System Monitor, Settings, Snake, Paint, About, Browser, Player.
- **Storage:** in-memory filesystem that auto-saves to an ATA disk and comes back after a reboot. SATA (AHCI), NVMe and USB mass-storage disks with FAT16, FAT32 or exFAT partitions (MBR or GPT, or a bare disk) are mounted under `/mnt/<name>` and can be read and written from the terminal and the Files app (`lsblk`, `mount`, `df`).
- **User mode:** programs run in ring 3 with their own page tables (NX, SMEP and SMAP on), preemptive scheduling, `fork`/`exec`, pipes and signals; ELF programs in `/bin` (`hello`, `zcalc`, `sh`, ...) start from the terminal (`run`, `ps`, `kill`, and `a | b` between programs). Snake and Notes are programs too, drawing through a window protocol. The `user/` crate is the tiny standard library for writing more.
- **CPU:** every core found in the ACPI tables is started (`cpus`, `smptest`); extra cores run parallel jobs, the desktop and user programs stay on the boot core.
- **Sound:** an Intel AC'97 driver and a WAV player (Player app, `play`, `beep`, `volume`) with a startup chime.
- **Input:** PS/2 keyboard and mouse (with scroll wheel), and USB keyboards and mice through an xHCI controller, including behind hubs and hot-plugged (`lsusb` lists them).
- **Network:** Intel e1000, Realtek RTL8139 and virtio-net (legacy and 1.0) drivers, DHCP, IPv6 (SLAAC, RDNSS, DHCPv6), DNS, TCP and HTTP, HTTPS (TLS 1.3, with a TLS 1.2 fallback; certificates checked against the Mozilla root list); `curl`, `wget`, `ping`, `traceroute`, `chat`, `nslookup`.
- **Browser (experimental):** text-and-image reader with links, history and basic CSS (colours, backgrounds, sizes, alignment); no JavaScript yet.
- **Safety net:** CPU exceptions and Rust panics land on a proper panic screen instead of a triple fault.

## Prerequisites
Rust (`rustup target add x86_64-unknown-none`), NASM, QEMU, binutils (`ld`), GRUB + xorriso.

```bash
# Arch
sudo pacman -S nasm qemu-full grub xorriso
# Debian/Ubuntu
sudo apt install nasm qemu-system-x86 grub-pc-bin xorriso
```
macOS/Windows: use a Linux VM or WSL2.

## Build and run
```bash
./build.sh all     # build, make the ISO, boot in QEMU
./build.sh build   # just build zos.iso (and create the zos.img disk on first run)
./build.sh run     # boot the last build
```
`zos.img` is the persistent disk. Delete it to reset the filesystem.

## Testing
```bash
./build.sh build && tools/smoke.sh   # boot headless in QEMU, screenshot it, fail if the screen is blank
```
CI runs the same two commands on every pull request and keeps the ISO and the screenshot as a build artifact.

## Using it
| Action | How |
| --- | --- |
| Move / resize a window | Drag the title bar / bottom-right corner |
| Maximize | Double-click the title bar or the green button |
| Switch windows | Alt+Tab, or click the panel task list |
| Close window | Red button or Alt+F4 |
| New terminal | Ctrl+Alt+T or `open terminal` |
| Calculator / Settings / Clock | Ctrl+Alt+C / Ctrl+Alt+S / Ctrl+Alt+K |
| Change theme | Panel tray icon, the launcher, or `theme dark|light` |
| Save in Notes | Ctrl+S |

Terminal: type `help`. Highlights: `ls cd cat mkdir rm mv cp tree`, `echo hi > file`, `edit file`, `view file`,
`calc (2+3)*7`, `zfetch`, `theme light`, `sync`, `panic` (see the panic screen).

## Networking

zOS has an Intel e1000 driver (QEMU's default NIC; many real Intel PCI NICs too), DHCP, DNS, TCP and HTTP. In the terminal: `ifconfig`, `ping`, `traceroute <host>`, `nslookup`, `curl <url>`. `chat listen <port>` and `chat connect <host> <port>` talk to another machine over one TCP connection.
HTTPS uses TLS 1.3, and TLS 1.2 (ECDHE with AES-128-GCM) for servers that do not speak 1.3 (`curl --tlsv1.2` forces it). It checks every server certificate: the chain must reach a root from the built-in Mozilla list, the dates and the site name must match, intermediates must be allowed to sign (including their name constraints), and a missing intermediate is fetched from the certificate's own address. A site that fails the check is refused with a warning page (`curl -k` or the browser's "Continue anyway" skips the check on purpose). Certificate dates are checked against the RTC, so a wrong clock shows up as "expired" or "not valid yet".

`browse [url]` (or the launcher) opens the experimental browser: it renders text, links, tables, simple flexbox and grid layouts, and PNG, JPEG, GIF (first frame), lossless WebP and SVG images, and applies a small subset of CSS from `<style>` blocks, linked stylesheets (up to four per page) and `style=""` attributes: colours, backgrounds, font size and weight, text alignment, margins, `display: none` and `@media` queries (width, colour scheme; they are evaluated again when you resize the window across a breakpoint). Forms work: text fields, text areas, drop-downs, checkboxes, radio buttons and submit buttons send GET and POST requests (Tab moves between fields, Enter submits). Layout is simplified (no floats, absolute positioning or padding and borders on arbitrary boxes) and there is no JavaScript, so most modern sites still look wrong or empty.

### Packages, updates and the website

`pkg list`, `pkg search <word>`, `pkg install <name>`, `pkg upgrade` and `pkg remove <name>` install programs and files from the package index at `pkg.zosrs.com`. The index is signed with Ed25519 (the public key is built into zOS) and every file is checked against the SHA-256 in the index before anything is written. A package can need other packages (`textkit` and `toys` do); `pkg install` fetches them first and `pkg remove` refuses to break them. `pkg key` shows the trusted key and can replace it, for example for your own index. `update` asks `zosrs.com` for the latest version and `motd` prints a message of the day; both only run when you type them. `pkg repo <url>` points `pkg` somewhere else, for example a local web server while testing.

The website at [zosrs.com](https://zosrs.com) lives in `site/` (Next.js, see `CONTRIBUTING.md`). It serves the landing page, the docs, the package index and the small API the commands above talk to.

## Layout
A Cargo workspace. Dependencies point downwards only (`zos` -> `browser`/`apps` -> `wm` -> `gfx` -> `kernel`, and `net` -> `kernel`).
```
boot/boot.s   Multiboot2 -> long mode (4 GiB identity map) -> kernel_main
src/          the `zos` crate: kernel_main, boot splash, panic screen; ties everything together
kernel/       arch (GDT/IDT/PIC/CPUID), drivers (PIT, keyboard, mouse, RTC, ATA, PCI), mem (heap, Multiboot2), fs, proc (user mode)
user/         ulib (the user-mode library) and the example programs, built separately by build.sh
net/          e1000, RTL8139 and virtio-net drivers, smoltcp glue (DHCP/DNS/TCP), HTTP client, TLS 1.3 and 1.2 with certificate verification
gfx/          canvas, shapes, fonts (Liberation, SIL OFL), icons
wm/           window manager and desktop shell, the `App` trait, widgets, launcher
apps/         terminal, files, notes, monitor, snake, paint, about, and the shell
browser/      the experimental browser: HTML parser, CSS subset, PNG/JPEG decoding, page layout
docs/         architecture notes and screenshots
site/         the website: landing page, docs, downloads, package index and API (Next.js on Vercel)
tools/        gen_font.rs (panic-screen font), gen_roots.rs (root certificate store), smoke.sh (boot test), mkpkg.py (package index)
vendor/       embedded-tls with one patch (see vendor/embedded-tls/PATCHES.md)
```
See `docs/ARCHITECTURE.md` for how the pieces fit together.

## Roadmap
Done so far is in [CHANGELOG.md](CHANGELOG.md). What is planned, roughly in order:

- **User space:** run the rest of the apps (Terminal first) as programs instead of inside the kernel, and a per-core scheduler so user programs can use the other CPU cores.
- **Hardware:** Intel HD Audio, NTFS, interrupt-driven USB and disk drivers, and testing on real machines.
- **Network and web:** more CSS in the browser (padding, borders, floats), revocation checks, and eventually a JavaScript engine.
- **Project:** publish prebuilt ISOs, sign the packages, more packages, and a paste service for Notes.

## Contributing
See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test and write commits.

## License
See `LICENSE`.

<p align="center"><sub>made with Rust, QEMU and far too many late nights</sub></p>
