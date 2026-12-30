# zOS architecture

zOS builds as a Cargo workspace. Everything is `no_std`; the root crate `zos` is a static library that GRUB's
Multiboot2 stub (`boot/boot.s`) links against and jumps into (`kernel_main`).

## Crates

```
zos (src/)  entry point, boot splash, panic screen, hook wiring
 |- browser    HTML parser, CSS subset, PNG/JPEG decode, page layout, the Browser app
 |- apps       Terminal, Files, Notes, Monitor, Snake, Paint, About + the shell
 |   '- wm      desktop, window manager, launcher, widgets, the App trait
 |       '- gfx canvas, shapes, fonts, icons
 |- net        e1000, smoltcp (DHCP/DNS/TCP), HTTP, TLS
 '- kernel      arch, drivers, mem, fs, util
```

A crate may only use crates below it. `kernel` depends on nothing; `gfx` and `net` depend on `kernel`;
`wm` on `gfx`; `apps` and `browser` on `wm` (and `net`); the root crate on all of them.

## Hooks (how cycles are avoided)

| Hook | Set by | Used by | Why |
| --- | --- | --- | --- |
| `kernel::arch::idt::set_exception_hook` | `zos` (panic screen) | CPU exception handler | `kernel` cannot draw, `gfx` sits above it |
| `wm::set_app_factory` | `zos` | `Desktop` when it opens a window | `wm` must not know about concrete apps |
| `wm::set_poll_hook` | `zos` (`net::poll`) | `Desktop::run`, once per frame | `wm` must not depend on `net` |

## Boot flow
1. `boot/boot.s`: Multiboot2 header, 4 GiB identity map with 2 MiB pages, long mode, 1 MiB stack, call `kernel_main(mbi)`.
2. `zos::kernel_main`: heap, Multiboot2 parse, GDT/IDT, framebuffer + fonts, window-manager init and hooks.
3. Splash steps: PIC/PIT/mouse, network adapter (`net::init`, DHCP), filesystem (restored from the ATA disk).
4. `Desktop::new()`, two startup windows, then `Desktop::run()` forever.

## Adding things
- **An app:** write a type that implements `wm::app::App` in `apps/src/`, add a variant to `wm::app::AppKind`
  (label, icon, default size), and add it to `apps::create`. Add a shell alias in `apps/src/shell.rs` if wanted.
- **A driver:** put it in `kernel/src/drivers/` (or `net/` for network devices) and initialise it in `kernel_main`.

## Storage
`kernel/src/drivers/ahci.rs` and `nvme.rs` are polled, one-command-at-a-time drivers (AHCI: SATA disks on the first controller found; NVMe: namespace 1 of the first controller, 512-byte sectors) that read and write through a bounce buffer, and `drivers/block.rs` names the disks (`sda`, `nvme0n1`; USB sticks continue the `sd` letters and are rescanned on hot-plug) and offers `read`/`write` by LBA. `fs/mount.rs` reads MBR and GPT partition tables (or a bare FAT16, FAT32 or exFAT disk) and wraps the two filesystems in one `Volume` type; `fs/fat32.rs` implements FAT32 and FAT16 (a fixed root folder, 16-bit entries) with long file names, and `fs/exfat.rs` implements exFAT (allocation bitmap, up-case table, entry sets with checksums, contiguous files without a FAT chain). Both do: listing, reading, creating, overwriting, deleting (recursively), renaming and moving, with every change written straight through to the disk. `Fs` in `fs/mod.rs` routes any path under `/mnt/<volume>/` to the volume and keeps everything else in the RAM filesystem; reads from a volume are cached until the next change. The legacy ATA disk that stores the RAM filesystem image is unchanged and is not mounted.

## USB
`kernel/src/drivers/usb/xhci.rs` is a polled xHCI host controller driver: it resets the controller, sets up the command and event rings, enumerates root ports (and hubs, recursively, with route strings and transaction-translator info), reads descriptors, and for every HID boot keyboard or mouse it configures an interrupt endpoint and keeps one transfer queued. `usb/hid.rs` turns boot-protocol reports into PS/2 scancodes (so the existing keyboard layer handles modifiers, Caps Lock and the Super key) and mouse events, and adds key repeat. The window manager's per-frame poll hook calls `usb::poll()`, which handles transfer events and hot-plug port changes; there are no interrupts, so there is no MSI setup. Besides boot devices, `usb/hid.rs` parses HID report descriptors (X, Y, wheel and button fields, with report ids) so absolute-position tablets work: coordinates are scaled to the screen and delivered as absolute mouse events. `usb/msc.rs` speaks the USB bulk-only transport and the SCSI commands INQUIRY, TEST UNIT READY, REQUEST SENSE, READ CAPACITY(10), READ(10) and WRITE(10) over bulk endpoints that `xhci.rs` configures (128 KiB bounce buffer, STALL recovery with reset-endpoint and set-dequeue); a stick that appears or disappears triggers a block and mount rescan. Not supported: UASP, 4096-byte-sector sticks, and devices behind more than four hubs.
- **A shell command:** add it to `COMMANDS` and the `match` in `apps/src/shell.rs`.

## User mode
`kernel/src/proc/` runs ELF programs in ring 3. `vm.rs` builds a page-table tree per process: the PML4 and PDPT are copies of the kernel's identity map (supervisor-only, so user code cannot touch it), except that the 0x40000000-0x7fffffff gigabyte is replaced by a private page directory of 4 KiB user pages, allocated from the kernel heap and freed when the process ends. `elf.rs` maps `PT_LOAD` segments there; the stack sits at the top (64 KiB, with `argc`/`argv` laid out for `_start`) and `brk` grows the heap above the image. `mod.rs` keeps the process table and a cooperative-with-preemption scheduler: the desktop loop's poll hook calls `schedule()`, which switches (`ctx_switch`) onto each runnable process's own kernel stack for one slice; the PIT interrupt of a process in ring 3 switches straight back, and blocking calls (`sleep`, `read` on an empty stdin) do the same. `syscall.rs` implements the `int 0x80` interface (number in `rax`, arguments in `rdi`, `rsi`, `rdx`, `r10`) and validates every user pointer by walking the process's own page tables; an exception in ring 3 kills only that process. The `user/` crate is a separate Cargo project (own target dir and linker script, base 0x40000000) that `build.sh` builds before the kernel; the kernel embeds the binaries and installs them in `/bin` at boot. 

Each process has an fd table (`Fd`: the terminal's stdin/stdout, a file, or one end of a pipe) and a shared `Console` (the output buffer and input queue the terminal reads and writes), so a pipeline's stages and a forked child all talk to the same terminal. `fork` copies the page tables page by page (no copy-on-write) and builds the child's kernel stack from a copy of the parent's trap frame with `rax = 0`, which `fork_tramp` pops and `iretq`s; `exec` loads the new image into a fresh address space, switches `cr3` and rewrites the trap frame in place; `wait` blocks in the `Poll` state (the scheduler wakes polling processes every pass) until a child is a zombie. Pipes are a 64 KiB ring with reader and writer counts kept by `PipeEnd`'s `Clone` and `Drop`, so a read returns 0 when the last writer is gone and a write raises `SIGPIPE` when the last reader is gone. Signals are a pending bitmask per process: `SIGKILL` and signals with the default action end a process at once, handled signals are delivered when it next returns to ring 3 (after a syscall or a timer interrupt) by pushing the interrupted frame and the restorer's address on the user stack and jumping to the handler; the restorer's `sigreturn` syscall pops the frame back (`cs`, `ss` and the flags are forced to safe values). Ctrl+C in the terminal sends `SIGINT` to every process sharing its console; `kill [-SIG] pid` does the rest. A process that dies is reported as exit status `128 + signal`.

`arch::enable_protections()` turns on EFER.NXE and CR4.SMEP/SMAP when the CPU has them; the ELF loader sets the NX bit on every page that is not in a `PF_X` segment (stack, heap, data) and refuses a segment that is both writable and executable. The kernel never dereferences user virtual addresses (it walks the page tables and uses physical addresses), so SMAP needs no `stac`/`clac`.

GUI programs use a small window protocol instead of drawing into the screen. `apps/src/remote.rs` is a window-manager `App` that starts a process with a `Gui` object (`proc/gui.rs`: size, title, the latest frame as a list of draw operations, and an event queue). The program calls `GUI_INFO`, `GUI_EVENT` (keys, mouse, resize, focus, close), `GUI_TITLE` and `GUI_PRESENT`, which hands over the whole frame as bytes: fill, rounded rectangle, ring, circle, line, text (face and size), clip and so on, with theme colours as ids (`0xFE0000nn`) that the window manager resolves at draw time, so a program follows the dark and light themes and uses the system fonts without carrying any. `user/src/gui.rs` wraps this (`Window::poll`, drawing methods, `present`, `text_width`). Snake (`user/src/bin/snake.rs`) and Notes (`notes.rs`) run this way; closing the window sends the program a close event and kills it after 1.5 seconds if it has not left. `sh` is a small shell built only from `fork`, `exec`, `pipe`, `dup2`, `wait` and `chdir`. Not done: the Terminal and the other apps still run inside the kernel (their commands call kernel functions directly), a per-core scheduler, copy-on-write `fork`.

## Network cards and IPv6
`net/src/nic.rs` wraps the three drivers (`e1000.rs`, `rtl8139.rs`, `virtio.rs`) in one `Nic` enum that implements smoltcp's `Device`, so the rest of the stack does not care which card it got; the first card found wins (e1000, then virtio-net, then RTL8139). `virtio.rs` drives both the legacy (I/O port, device 0x1000) and the modern virtio 1.0 device (0x1041): the modern one is found through the vendor capabilities in PCI config space (common, notify and device config in memory BARs below 4 GiB), negotiates `VIRTIO_F_VERSION_1`, programs each split queue's descriptor, available and used addresses separately, and uses the 12-byte packet header. The RTL8139 and virtio-net drivers are polled, copy every frame, and allocate their rings and buffers from the (identity-mapped) heap. IPv6 is handled in `net/src/lib.rs`: the interface gets a link-local address from the MAC, a raw ICMPv6 socket sends router solicitations and receives router advertisements, and a /64 prefix with the autonomous flag becomes a global address (SLAAC). The router lifetime gives the default route, and the RDNSS option (type 25) gives IPv6 DNS servers. When the advertisement sets the O flag the client sends a DHCPv6 information request, and with the M flag a full solicit/advertise/request/reply exchange over a UDP socket on port 546 (DUID-LL, one IA_NA); the reply's address and DNS servers are applied. The resolver uses the IPv4 servers from DHCP and the IPv6 ones together, and works on a network with no IPv4 at all. `resolve` returns an `IpAddress` (A first, then AAAA), and `Tcp::connect` and `ping` take either family. `traceroute` sends ICMP echo requests with a growing hop limit from an ICMP socket and reads the "time exceeded" replies from a raw ICMPv4 socket, matching them by the identifier and sequence number inside the quoted packet. `Tcp::listen` accepts one connection, and `chat` uses it with `Tcp::connect`; a terminal job can set `wants_input` to receive typed lines in its `input` queue.

## Sound
`kernel/src/drivers/ac97.rs` drives an Intel AC'97 controller (mixer on BAR0, bus master on BAR1): it releases the codec from cold reset, sets the volume registers and plays through the PCM-out channel's buffer descriptor list, 32 entries of 8192 samples each. `poll()` (called from the window manager's poll hook) tracks the current buffer index, refills buffers the hardware has finished with from a queue of 48 kHz stereo samples, advances the last-valid index, and restarts the channel if it ran dry. `drivers/audio.rs` sits on top: integer sine synthesis, tone and chime helpers, and a WAV decoder with linear-interpolation resampling. There are no interrupts and no HD Audio support.

## Multiple cores
`arch/acpi.rs` finds the MADT (from the Multiboot2 ACPI tag, falling back to a BIOS-area scan for the RSDP) and lists the enabled local APICs. `arch/apic.rs` turns on the boot processor's local APIC with LINT0 as ExtINT, so the legacy PIC keeps delivering IRQs, and sends INIT and SIPI IPIs. `arch/smp.rs` copies a trampoline (16-bit real mode, then 32-bit protected mode with a temporary GDT, then long mode with the boot page tables) to 0x8000 and starts the cores one at a time, each with its own 64 KiB stack; an application processor loads the kernel GDT and IDT, enables its APIC and then spins on a generation counter, running whatever job the boot core posts and reporting a result. Interrupts stay disabled on the extra cores. The heap lock is what makes allocation from several cores safe; nothing else in the kernel is, which is why the extra cores only run self-contained jobs.

## The browser
`browser/src/html.rs` is a forgiving single-pass HTML parser that produces a flat list of blocks (paragraphs, headings, list
items, quotes, preformatted text, rules, images and form controls) with styled spans. CSS comes from `<style>` blocks,
`style=""` attributes and linked stylesheets: when a page has `<link rel="stylesheet">` the browser fetches up to four sheets
(screen media only), waits for them (at most ten seconds), and parses the page again with their rules first.

Forms are parsed into `Doc::forms` and `Doc::fields`; every visible control is a block of its own, and controls that follow
each other in the source share a row. The values you type live in the history entry, not in the parsed document, so going back
keeps them. Submitting builds an `application/x-www-form-urlencoded` body from the successful controls (text, hidden, checked
boxes and radios, the selected option, the button that was used) and either appends it to the action URL (GET) or sends it with
`http::post_form` (POST); redirects other than 307 and 308 turn a POST into a GET. Reloading a page that came from a POST sends
it again.

`@media` rules are evaluated while parsing, against a `css::Env` (window width, dark or light theme): `min-width`, `max-width`,
range syntax such as `(width >= 600px)`, `prefers-color-scheme`, `and`, `not`, commas, and the media types `screen` and `all`;
`@supports`, `@layer` and `@container` blocks are applied as if they matched. Every width that a query compared with is kept in
`Doc::media_breaks`; when the window is resized across one of them the history entry's source (the HTML plus the fetched
stylesheets) is parsed again, so a page reacts to the window width without a reload. Pages without width queries are not kept.

Layout is a recursive function over blocks. A `<table>` becomes one `Kind::Grid` block that owns its rows and cells, and every
cell owns its own list of blocks, so tables nest. A container with `display: flex` (row direction) or a `display: grid` with
`grid-template-columns` becomes a grid block in the same way, one cell per child element. `flow()` lays out a list of blocks inside
a horizontal range; `grid()` measures the natural and minimum width of every cell (`measure()`), picks column widths
(`fit()`: natural widths when they fit, otherwise the minimum plus a share of what is left) and calls `flow()` for each cell inside
its column. Flex rows honour `flex-grow`, `gap`, `justify-content` and `flex-wrap`; grids honour `fr`, pixel and
`repeat(auto-fit, minmax(...))` tracks. Nesting stops at five levels.

Images are decoded by `imgdec.rs`. PNG and JPEG use `zune`; `gif.rs` (LZW, first frame, transparency, interlacing),
`webp.rs` (the lossless VP8L format with all four transforms, colour cache and meta prefix codes; lossy VP8 is not supported) and `svg.rs`
(a small renderer: shapes, paths with curves, transforms, fills and strokes with an anti-aliasing scanline filler; no gradients,
text, clipping or CSS) are written in this repository.

## Packages, updates and the website
`apps/src/pkg.rs` implements `pkg`. The index is a JSON file (`format`, `updated`, and `packages`, each with a name, a
version, a kind, a description, an optional `depends` list of package names, and a list of files with `path`, `dest`, `size` and `sha256`); `net/src/json.rs` is a
small parser for it (objects, arrays, strings, integers, nesting limited to 16 levels). To install a package it
downloads every file over the same HTTP/TLS client as `curl`, checks the size and the SHA-256 (`net::sha256_hex`), and
only when all files pass does it write them, creating folders as needed. What was installed is recorded in
`/etc/pkg/installed`, and the index address in `/etc/pkg/repo` (default `https://pkg.zosrs.com`). Paths are
sanity-checked: destinations must be absolute, free of `..` and outside `/mnt`, and files are capped at 8 MiB.

The index is signed: `tools/mkpkg.py` signs the exact bytes of `index.json` with an Ed25519 key that is kept outside the repository
(`~/.config/zos/pkg-signing.key`, created by `mkpkg.py --genkey`) and writes the hex signature to `index.json.sig`. `pkg` downloads
both, checks the signature with `ed25519-compact` against the public key compiled into `apps/src/pkg.rs` (or the one in `/etc/pkg/key`,
which `pkg key` manages; `pkg key off` skips the check) and refuses the index on any mismatch or when the signature is missing. The
files themselves are covered by the SHA-256 values inside the signed index. Dependencies are resolved depth first before anything is
downloaded (unknown names and loops are errors); installed packages record what they need in the fourth column of
`/etc/pkg/installed`, and `pkg remove` refuses to remove a package another one needs unless `-f` is given. There is no rollback
protection: an old, correctly signed index would still be accepted.
`pkg upgrade` installs a package again when the index version is newer than the recorded one, and then deletes the files the old version had and the new one does not.
`update` and `motd` fetch `/api/latest` and `/api/motd` from `zosrs.com` and print the answer.

`site/` is the website: a Next.js app (App Router, Tailwind, static pages) deployed on Vercel. `proxy.ts` maps
`wiki.`, `dl.` and `pkg.` onto the docs, downloads and package pages. `scripts/sync-content.mjs` copies the docs and the
screenshots from the repository and counts lines of Rust for the front page, so the site always matches the code.
`tools/mkpkg.py` builds the packages: it copies the programs from `user/bin`, generates the sample sounds and text, and
rewrites `site/public/pkg/index.json` with sizes and hashes.

## Building
`./build.sh build` first builds the user programs (`user/`), then runs `cargo build --release --target x86_64-unknown-none`, links `libzos.a` with the boot stub
using `linker.ld`, and makes a GRUB ISO. `.cargo/config.toml` holds the target, the linker script and the
software-crypto cfg flags (the target has no SSE).

## TLS and certificates
`net/src/http.rs` opens TLS 1.3 connections with `embedded-tls` (AES-128-GCM, P-256 key exchange). The library's own
verifier checks one fixed CA and never looks at the CA flag of intermediates, so it is not used. `net/src/verify.rs`
is zOS's own `TlsVerifier`: it builds a path from the server's leaf through the intermediates it sent to a root in
`net/src/roots.bin`, and checks on the way that every issuer is a CA allowed to sign (basic constraints, path length,
key usage), the dates, the server-auth usage, and that the leaf's subject alternative names match the host (wildcards
only for one leading label, IP addresses against IP entries). Signatures: RSA PKCS#1 v1.5, ECDSA P-256 and P-384 for
certificates; ECDSA and RSA-PSS for the handshake. `net/src/names.rs` applies the name constraints of every CA on the path to
the leaf's DNS and IP names (permitted and excluded subtrees). Servers that forget to send an intermediate are handled in
two steps because the verifier is synchronous: when no path is found, `verify_chain` remembers the `caIssuers` address of the
last certificate it could follow (`http://` only); `http.rs` then fetches it, hands it to `verify::add_intermediate` (which keeps up
to 24 for the session, DER or PEM) and connects again, up to four times, since the missing piece can be several links long.
The fetched certificate is untrusted data like any other: it only helps if its signatures chain to a root. Not implemented:
revocation (CRL/OCSP), RSA-PSS certificate signatures, PKCS#7 bundles from `caIssuers`.
`embedded-tls` lives in `vendor/` with a one-line patch that makes the certificate types nameable (see `PATCHES.md`).
`roots.bin` is regenerated from a PEM bundle with `tools/gen_roots.rs`.

`embedded-tls` only speaks TLS 1.3, so `net/src/tls12.rs` is a small TLS 1.2 client for the servers that do not. `http.rs`
tries TLS 1.3 first; when the handshake fails for a reason other than the certificate (or `curl --tlsv1.2` asks for it),
it reconnects and runs the TLS 1.2 handshake instead. It offers `ECDHE-ECDSA-AES128-GCM-SHA256` and
`ECDHE-RSA-AES128-GCM-SHA256` with the P-256 curve and the extended master secret. The key exchange parameters are signed by
the server's certificate; `verify.rs` exposes `verify_chain` and `verify_scheme` so both TLS versions share the same chain
building and signature checks. The PRF is HMAC-SHA-256, records are sealed with AES-128-GCM, and there is no session
resumption, renegotiation or client certificate support.

## Tools
`tools/gen_roots.rs` turns a PEM CA bundle into `net/src/roots.bin`:
`rustc -O tools/gen_roots.rs -o /tmp/gen_roots && /tmp/gen_roots /etc/ssl/certs/ca-certificates.crt net/src/roots.bin`.
The checked-in file came from Arch's `ca-certificates-mozilla` 3.135 (113 roots).
`tools/gen_font.rs` rebuilds `gfx/src/font.bin`, the 8x16 bitmap font the panic screen draws with (it must work
without the heap, so it avoids `fontdue`). Compile and run it with the host toolchain:
`rustc -O tools/gen_font.rs -o /tmp/gen_font && /tmp/gen_font [font.psfu.gz] [output]`. It needs `gzip` on the PATH.
