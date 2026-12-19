# zOS

A hobby x86_64 operating system written in Rust: its own bootstrap, drivers, filesystem,
window manager and apps, all in a single freestanding kernel (`no_std`, no libc).

- **Desktop:** software-rendered, native-resolution compositor with a KDE-style panel, virtual desktops,
  window snapping, an Alt+Space launcher, and dark/light modes.
- **Apps:** Terminal, Files, Notes, System Monitor, Snake, Paint, About, Browser.
- **Storage:** in-memory filesystem that auto-saves to an ATA disk and comes back after a reboot.
- **Input:** PS/2 keyboard and mouse (with scroll wheel).
- **Network:** Intel e1000 driver, DHCP, DNS, TCP and HTTP, HTTPS (TLS 1.3, certificates not verified yet); `curl`, `ping`, `nslookup`.
- **Browser (experimental):** text-and-image reader with links and history; no JavaScript or CSS yet.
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

## Using it
| Action | How |
| --- | --- |
| Move / resize a window | Drag the title bar / bottom-right corner |
| Maximize | Double-click the title bar or the green button |
| Switch windows | Alt+Tab, or click the panel task list |
| Close window | Red button or Alt+F4 |
| New terminal | Ctrl+Alt+T or `open terminal` |
| Change theme | Panel tray icon, the launcher, or `theme dark|light` |
| Save in Notes | Ctrl+S |

Terminal: type `help`. Highlights: `ls cd cat mkdir rm mv cp tree`, `echo hi > file`, `edit file`,
`calc (2+3)*7`, `zfetch`, `theme light`, `sync`, `panic` (see the panic screen).

## Networking

zOS has an Intel e1000 driver (QEMU's default NIC; many real Intel PCI NICs too), DHCP, DNS, TCP and HTTP. In the terminal: `ifconfig`, `ping`, `nslookup`, `curl <url>`.
HTTPS uses TLS 1.3 but does **not** verify server certificates yet, and some servers fail the handshake.

`browse [url]` (or the launcher) opens the experimental browser: it renders text, links and PNG/JPEG images. There is no JavaScript or CSS, so most modern sites look wrong or empty.

## Layout
```
boot/boot.s        Multiboot2 -> long mode (4 GiB identity map) -> kernel_main
src/arch/          GDT/TSS, IDT + ISR stubs, PIC, port I/O, CPUID
src/drivers/       PIT, keyboard, mouse, RTC, ATA PIO, PCI, Intel e1000
src/mem/           heap allocator, Multiboot2 parsing
src/gfx/           canvas, shapes, fonts (Liberation, SIL OFL), icons
src/gui/           window manager (desktop.rs), app trait, widgets
src/apps/          terminal, files, notes, monitor, snake, paint, about, browser (+ html, imgdec)
src/net/            smoltcp glue, DHCP/DNS/TCP, HTTP client, TLS, curl/ping commands
src/fs/            in-memory filesystem + disk persistence
src/shell.rs       shell commands
```
Fonts are Liberation Sans / Mono (SIL OFL), rasterised with `fontdue`.

## License
See `LICENSE`.
