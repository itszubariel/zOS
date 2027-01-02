# Changelog

## [0.29.1] - 2027-01-02
A browser crash fixed and the desktop in the website's colours.

### Fixed
- Clicking a link that leads from a page with links to a page with fewer (for example example.com from the start page) no longer ends in a kernel panic. The browser kept the number of the link under the mouse and looked it up on the new page; the lookup is now checked and the hover is cleared whenever a page changes.

### Changed
- The desktop accent is ice blue instead of purple, in both the dark and the light theme, matching the website. The screenshots on the website and in the README were retaken with it.
- The zOS logo is the pixel Z from the website on the boot screen, in the taskbar and in About zOS.
- The boot screen shows progress as a row of pixel blocks instead of a thin line.
- The wallpaper is no longer flat black: it has a soft gradient, a faint ice glow, a dot grid and the pixel Z in the middle in place of the word zOS.

### Known issues
- The Paint icon and the colour bar in `zfetch` still use their own colours.
- The light theme with the new accent has only had a quick look.

## [0.29.0] - 2027-01-02
A new website.

### Added
- The website was redesigned around a pixel look: a hero with a live pixel field that the cursor paints on, a scroll-driven boot sequence (firmware, bootloader, kernel, drivers, framebuffer, desktop) and layer stack that stop at every step, a bento of what is inside, the real screenshots as a stacked 3D view, a horizontal release timeline and a pixel-built zOS wordmark in the footer. Mouse-wheel scrolling is smoothed, and a trail of fading pixels follows the cursor.
- New docs pages with a contents list, a changelog with a version jump list, a download page built around the latest ISO (checksum and QEMU commands with copy buttons), a searchable package browser and a kernel-panic style 404.
- The status page keeps an uptime history: a scheduled job checks every endpoint every five minutes and the page shows the last 30 days as one bar per day.

### Changed
- The site uses one colour, ice blue, on a near-black (or near-white) base; the old purple, rose, teal and green are gone.
- The navigation follows the page: on the landing page it lists every section, on other pages it lists the pages. Links to a section no longer add `#` to the address.
- The nav logo and the tab icon are the same pixel Z.
- The landing page no longer has the simulated desktop; the desktop itself is shown in the boot sequence and the screenshots.

### Known issues
- The desktop's own accent colour is still the old purple, so the screenshots on the site do not match the new palette yet.
- The scroll stops apply to a mouse or trackpad only; on touch screens a quick swipe can still skip steps.
- The uptime history starts empty and fills in as the scheduled check runs.

## [0.28.1] - 2027-01-02
Start menu fix.

### Fixed
- The start menu now fits all 13 applications: the last row (About zOS) no longer runs into the footer buttons. On a screen too short to show every row the list scrolls with the arrow keys and the mouse wheel, and a scroll bar shows where you are.

## [0.28.0] - 2026-12-30
User space: fork, exec, pipes, signals, NX/SMEP/SMAP, and Snake and Notes as programs.

### Added
- `fork`, `exec`, `wait`, `pipe`, `dup2`, `chdir` and `getppid` system calls, a per-process file descriptor table (terminal, files,
  pipes) and exit statuses that reach the parent. `/bin/sh` is a small shell written with them: pipelines (`a | b | c`),
  redirects (`>`, `>>`, `<`), `cd`, `pwd`, `exit` and `$?`.
- In the terminal, `a | b` connects programs in `/bin` with pipes (for example `yes | head -n 3`); `head` and `yes` are new
  programs, and `wc` reads standard input.
- Signals: `kill`, `sigaction` and `sigreturn`; `SIGINT`, `SIGTERM`, `SIGKILL`, `SIGUSR1`/`2`, `SIGPIPE` and `SIGCHLD`. Programs
  can catch, ignore or leave them at the default. Ctrl+C in the terminal sends `SIGINT` to the whole pipeline, `kill -USR1 <pid>`
  (or `-INT`, `-TERM`, `-KILL`, `-<n>`) sends others, and a program killed by a signal reports `128 + signal`.
- NX is enforced on user pages (stack, heap and data cannot run code; a segment that is both writable and executable is
  refused), and SMEP and SMAP are switched on when the CPU supports them. `nxtest` shows each case.
- A window protocol for programs (`GUI_*` system calls and `ulib::gui`): events in, a frame of draw operations out, theme colours
  and the system fonts resolved by the desktop. Snake and Notes now run as ordinary processes (`/bin/snake`, `/bin/notes`).
- `ps` shows the parent pid, and shows waiting processes.

### Changed
- Closing a Snake or Notes window ends its process (after a close event; it is killed after 1.5 seconds if it does not leave).
- A crash in a program is now reported as "segmentation fault: read/write/execute of ... address" and exit status 139.

### Known issues
- Only Snake and Notes were moved out of the kernel. The Terminal (and Files, Paint, Settings and the rest) still run inside
  the kernel, because their commands call kernel functions (network, disks, packages) that have no system calls yet.
- `fork` copies every page (no copy-on-write); there are at most 64 live processes and 64 open files per process.
- Processes still run one at a time on the boot core; the other cores are not used for them.
- Signals are delivered on the way back to ring 3 (after a system call or a timer tick); a program is woken from `read`, `wait`
  and `sleep` by a signal, but a call that is already running in the kernel is never cut short.
- Notes does not warn about unsaved changes when its window is closed, and only edits ASCII text.
- SMAP is switched on but cannot be exercised by a test program, because the kernel never touches user addresses directly.
- The program list in the package index was rebuilt with this version of the user library; redeploy the index with it.

## [0.27.0] - 2026-12-30
IPv6 DNS without static config, and the modern virtio-net.

### Added
- IPv6 DNS servers from router advertisements (RDNSS) and from DHCPv6. When a router sets the O flag zOS sends a DHCPv6
  information request; with the M flag it asks for an address (solicit, request) and uses it next to the SLAAC one.
- Name resolution works on an IPv6-only network (no DHCPv4 lease needed); `ifconfig` shows `dns6` and the DHCPv6 address.
- virtio-net 1.0 (the non-legacy device, `disable-legacy=on` in QEMU, as used by most cloud hosts); the card is listed as
  `virtio-net (1.0)` or `virtio-net (legacy)`.

### Changed
- The interface keeps up to six addresses (it was four).

### Known issues
- DHCPv6 asks for one non-temporary address and DNS servers only: no prefix delegation, no rapid commit, no renew or
  rebind (the address is not refreshed when its lease runs out), and only the first server to answer is used.
- RDNSS lifetimes are read but not expired, and DNS search lists (DNSSL, DHCPv6 option 24) are ignored.
- Modern virtio-net needs its memory BARs below 4 GiB, uses one queue pair and no offloads.
- Tested in QEMU with user networking (which sends RDNSS itself), and with a small script on a socket network playing the
  router and DHCPv6 server (SLAAC+RDNSS, stateless and stateful). A tap bridge needs root and was not used.

## [0.26.0] - 2026-12-27
USB storage, tablets, FAT16 and exFAT.

### Added
- USB mass storage (bulk-only transport, SCSI READ/WRITE(10)): a stick shows up as the next `sdX` disk, is mounted under `/mnt`
  and can be plugged in or pulled out while zOS runs.
- FAT16 read/write next to FAT32, and exFAT read/write (long names, folders that grow, files stored contiguously or chained).
  `lsblk`, `mount` and `df` show the filesystem type.
- USB report-descriptor parsing and absolute pointers: a `usb-tablet` moves the cursor to the exact spot and clicks work.

### Changed
- Disks are named in the order found: SATA and USB share the `sd` letters, NVMe keeps `nvme0n1`.

### Known issues
- Bulk-only transport only (no UASP), 512-byte-sector sticks only, one transfer at a time and polled, so it is slow.
- FAT16 volumes whose fixed root folder is not a whole number of clusters are not mounted, and that root cannot grow ("root folder is full").
- exFAT: no timestamps updates on folders, no volume-dirty flag, files are limited to 48 MiB when read, and a file with extended
  entries from other systems loses them when renamed.
- Tested in QEMU only (usb-storage and usb-tablet), checked with fsck.fat and fsck.exfat; not tried on real sticks or tablets.

## [0.25.0] - 2026-12-27
Browser and TLS: @media queries, name constraints and missing intermediates.

### Added
- `@media` in the browser's CSS: `min-width`, `max-width`, range syntax (`width >= 600px`), `prefers-color-scheme`, `and`, `not`,
  comma lists, and `media=""` on `<style>` and `<link>`. Rules inside `@supports` and `@layer` are applied too, and `@import` no
  longer swallows the next rule.
- Pages re-evaluate their width queries when the window is resized across a breakpoint.
- TLS: name constraints of issuing authorities (DNS and IP subtrees, permitted and excluded) are enforced on the server's names.
- TLS: when a server does not send its intermediate certificate, zOS fetches it from the `caIssuers` address in the
  certificate (plain HTTP, up to four links) and keeps it for the rest of the session.

### Changed
- `curl` and the browser show "Fetching the missing intermediate certificate" while that happens.

### Known issues
- `@media` has no `orientation: portrait`, height queries or container queries (height queries count as true), and
  `prefers-color-scheme` follows the zOS theme at the time the page was loaded or last re-evaluated.
- A fetched intermediate is not checked for revocation, and only DER or PEM answers are understood (not PKCS#7 bundles).
- Name constraints were tested with certificates made for the test, not against a public site that uses them.

## [0.24.0] - 2026-12-26
Packages: a signed index and dependencies between packages.

### Added
- The package index is signed with Ed25519. `pkg` downloads `index.json.sig`, checks it against the public key built into zOS
  and refuses an index with a wrong or missing signature. The SHA-256 of every file is part of the signed index.
- `pkg key` shows the key in use; `pkg key <64 hex digits>` trusts another key (your own index), `pkg key off` skips the check
  and `pkg key reset` goes back to the built-in key.
- Packages can list `depends`. `pkg install` installs what a package needs first (and says so), `pkg upgrade` installs new
  dependencies, `pkg info` and `pkg installed` show them, and `pkg remove` refuses to remove a package another one needs
  (`-f` forces it).
- Two bundle packages that use this: `textkit` (needs grep and rev) and `toys` (needs guess, life and mandel).
- `tools/mkpkg.py` signs the index; `--genkey` creates the key and `--pubkey` prints the public key.

### Changed
- The packages page and the terms say that the index is signed.

### Known issues
- No rollback protection: an old index that was signed with the right key is still accepted. There is no key rotation or revocation.
- Dependencies are by name only, with no version ranges, and an installed dependency counts whatever its version.
- The signing key is a file on one computer; anyone with it can publish packages.

## [0.23.0] - 2026-12-26
Browser: tables, flexbox and grid layouts, and GIF, WebP and SVG images.

### Added
- Tables in the browser: rows, cells, `colspan`, header cells, borders, `width`, nested tables and table-based page layouts
  such as Hacker News.
- `display: flex` rows (`gap`, `flex-grow`, `justify-content`, `flex-wrap`) and `display: grid` with `grid-template-columns`
  (`fr` and pixel tracks, `repeat()`, `auto-fit` with `minmax`). `margin: auto` centres tables and flex rows.
- Image formats: GIF (first frame, transparency, interlaced), lossless WebP (VP8L) and SVG (shapes, paths, curves,
  transforms, fills and strokes), all decoded by code in this repository.

### Changed
- Layout code is a recursive `flow()` so every cell lays out its own blocks.
- Blocks inside cells use smaller spacing than blocks in the page body.

### Known issues
- Flex and grid cover the common cases only: no column direction with reversed order, no `order`, `align-items`, grid areas or
  row tracks, and no padding or borders on arbitrary boxes.
- Lossy WebP and animated GIFs and WebPs are not shown (an animated GIF shows its first frame). SVG has no gradients, text,
  clipping, masks or CSS styling.
- Images still sit on their own line, even when several `<img>` tags follow each other.

## [0.22.0] - 2026-12-25
Browser: TLS 1.2, linked stylesheets and forms.

### Added
- TLS 1.2 client (`net/src/tls12.rs`). The browser and `curl` try TLS 1.3 first and fall back to TLS 1.2
  (ECDHE with AES-128-GCM, RSA or ECDSA certificates) for servers that do not speak 1.3, with the same certificate checks.
  `curl --tlsv1.2` forces it, and `curl` prints which version was used.
- The browser loads linked stylesheets (`<link rel="stylesheet">`, up to four per page, screen media only).
- Forms in the browser: text and password fields, text areas, drop-downs, checkboxes, radio buttons and submit buttons.
  Tab and Shift+Tab move between controls, Enter submits, and GET and POST (`application/x-www-form-urlencoded`) are supported.
- The browser's status bar shows the TLS version of the page.

### Changed
- The home page of the browser and the docs no longer say that TLS 1.2 servers and external stylesheets are unsupported.

### Known issues
- TLS 1.2 offers only P-256 and AES-128-GCM: servers that need other curves or ciphers still fail. No session resumption.
- Forms have no caret movement inside a field (typing appends, Backspace deletes the last character), no file uploads and no
  `multipart/form-data`. Checkbox labels only sit on the same row when the text is short.
- Pages that depend on JavaScript for their forms still do not work.

## [0.21.0] - 2026-12-25
Small fixes: a hostname you can change, traceroute, a chat tool and pkg upgrade.

### Added
- `traceroute <host>` shows the routers on the way to an IPv4 host: three probes per hop, up to 16 hops.
- `chat listen <port>` and `chat connect <host> <port>` talk over one TCP connection. A line typed in the terminal is
  sent when you press Enter; Ctrl+C leaves.
- `pkg upgrade [name]...` installs newer versions of installed packages and removes files the new version no longer has.
- `hostname <name>` changes the computer name. Settings has an editable Hostname row too. The name is saved in
  `/etc/hostname` and used by the shell prompt of new terminals.

### Changed
- Terminal jobs can read typed lines (used by `chat`).

### Known issues
- `traceroute` is IPv4 only. `chat` is plain text with no encryption and no name check, so use it on a network you trust.
- The hostname is not announced over DHCP or mDNS.

## [0.20.0] - 2026-12-21
Domain services: a package manager and update check that talk to zosrs.com.

### Added
- `pkg list | search | info | install | remove | installed | repo`: installs programs and files from the package index.
  Every file's size and SHA-256 are checked before anything is written, and nothing is written if one file fails.
- `update` compares this version with the latest release published at `zosrs.com/api/latest`; `motd` prints the message
  of the day from `zosrs.com/api/motd`. Both run only when typed.
- A small JSON parser and `sha256_hex` in the `net` crate.
- Eight packages: the programs `primes`, `grep`, `rev`, `life`, `mandel` and `guess`, a `music-pack` of three tunes for
  the Player, and a `cheatsheet` of shortcuts and commands. They are built by `tools/mkpkg.py`.
- The browser's start page links to `zosrs.com/start`, a page written for the zOS browser.

### Known issues
- Packages are hashed but not signed: a compromised index could hand out any file. Do not point `pkg repo` at a server you do not trust.
- No dependencies between packages, no upgrade command (install again to replace), and only single-file or flat packages.
- Tested against a local web server in QEMU, including a tampered file that was rejected. The real `pkg.zosrs.com` over HTTPS was not reachable when this was written.

## [0.19.0] - 2026-12-21
The website.

### Added
- `site/`: the zosrs.com website, a Next.js app for Vercel with a landing page, the docs (generated from the repository),
  a download page, a package catalogue, a status page, privacy, terms and contact pages, and a start page for the zOS browser.
  Light and dark themes, documented in `site/DESIGN.md`.
- The small API the OS uses: `/api/latest` and `/api/motd`.
- `wiki.`, `dl.` and `pkg.` subdomains are served by the same app.
- CI builds the site.

### Known issues
- No prebuilt ISO is published yet, so the download page shows how to build it yourself.
- The subdomains need to be added to the Vercel project as domains before they resolve.

## [0.18.0] - 2026-12-21
Project docs.

### Added
- Screenshots in the README (`docs/screenshots/`), a roadmap section and a link to the new `CONTRIBUTING.md`, which
  covers building, testing with QEMU for each kind of hardware, and the commit and pull request style used here.

## [0.17.0] - 2026-12-21
More than one CPU core.

### Added
- ACPI MADT parsing (the table list comes from the Multiboot2 ACPI tag, or a scan of the BIOS area), local APIC
  setup on the boot processor with the legacy PIC interrupts kept working, and INIT/SIPI startup of every other
  enabled core through a real-mode trampoline at 0x8000 that walks 16-bit, 32-bit and long mode.
- A job runner (`arch::smp::run`) that runs a function on N cores and collects the results.
- The kernel heap is now protected by an interrupt-safe spinlock, so other cores can allocate.
- Terminal: `cpus` lists the cores, `smptest` counts primes on one core and then on all of them and prints the
  speedup (about x3.8 on 4 cores in QEMU). `cpu` and Settings show the core count; the boot splash mentions it.

### Known issues
- Only the boot processor runs the desktop, the drivers, interrupts and user programs. The other cores only run
  jobs handed to them with `smp::run`: the rest of the kernel is not thread-safe, so a per-core scheduler for user
  processes (which needs per-CPU TSS and kernel stacks, a local APIC timer and locking in the kernel) is still to do.
- No x2APIC, no IOAPIC (the PIC is still used), no CPU hot-plug, at most 16 cores. Tested in QEMU only.

## [0.16.0] - 2026-12-21
Sound.

### Added
- An Intel AC'97 audio driver (`kernel/src/drivers/ac97.rs`): polled, streams 48 kHz stereo 16-bit PCM through a
  32-entry buffer ring that is topped up from the desktop loop, with a master volume.
- An audio layer (`drivers/audio.rs`): tone generation, a WAV decoder (PCM, 8 or 16 bit, mono or stereo, any
  sample rate, resampled to 48 kHz) and a startup chime once the desktop is up.
- Terminal: `beep [hz] [ms]`, `play <file.wav>` / `play stop`, `volume [0-100]`.
- A Player app (Launcher, or `open player`) that lists the WAV files in `/home/guest/Music` with duration, play,
  stop and volume controls. Three demo sounds (`chime`, `scale`, `alert`) are created there on first boot.
- Settings shows the sound card and volume.

### Known issues
- AC'97 only (QEMU's `-device AC97`; many older PCs). Intel HD Audio, which almost every real machine has, is not
  supported yet. Playback only: no recording, no MP3 or other compressed formats. The driver is polled, so a long
  stall of the desktop loop can make playback stutter. Tested in QEMU only, by recording its audio output.

## [0.15.0] - 2026-12-21
More network cards, IPv6 and `wget`.

### Added
- Realtek RTL8139 and virtio-net (legacy PCI interface) drivers next to the Intel e1000; the first card found is used
  (`ifconfig` now names it). The PCI helper also enables I/O space for cards that use port I/O.
- IPv6: a link-local address from the MAC, router solicitation and advertisement handling (SLAAC with /64
  prefixes), a default route through the advertising router, `ping` for IPv6 addresses, AAAA lookups when a name has
  no A record, and `[::1]:8080` style addresses in URLs. `ifconfig` shows the IPv6 addresses and router.
- `wget <url> [file]` downloads into a file (default name from the URL) with the same HTTPS checks as `curl`.
- The e1000 now receives multicast traffic (needed for neighbour discovery).

### Known issues
- virtio-net needs the legacy interface (QEMU's default); modern-only devices (`disable-legacy=on`) are not found.
- IPv6 is address and router only: no DHCPv6, no DNS servers from router advertisements (names resolve over IPv4
  DNS), no privacy addresses, no prefix lifetimes. Not done from the plan: `traceroute` and a TCP chat tool.
- Tested in QEMU only.

## [0.14.0] - 2026-12-21
User mode: programs run in ring 3 in their own address spaces.

### Added
- Ring 3, with user segments in the GDT, a TSS kernel stack per process and an `int 0x80` system call gate.
- Per-process page tables: each process gets its own PML4 and a private 1 GiB user window at 0x40000000 built from
  4 KiB pages. The kernel mappings are supervisor-only, so a program that touches kernel memory or an unmapped
  address takes a page fault and is killed; the kernel carries on.
- An ELF64 loader (static executables), a process table, and a round-robin scheduler with timer preemption: a
  program is cut off at the next 1 ms tick, and sleeping or input-waiting programs are skipped.
- System calls: exit, write, read, yield, sleep, getpid, brk, uptime, open, close, readdir, stat, mkdir, unlink, getcwd.
- A small user-mode library crate (`user/`, `ulib`) with the syscall wrappers, `print!`/`println!`, argument
  parsing and a heap, plus example programs: `hello`, `echo`, `cat`, `ls`, `wc`, `counter`, `spin`, `segv`, `zcalc`.
  `build.sh` builds them and the kernel embeds them under `/bin`.
- Terminal: `run <program>`, or just type a `/bin` program's name; `ps` and `kill <pid>`. Output streams into the
  terminal, typed lines go to the program's stdin, Ctrl+C kills it and Ctrl+D closes its input.

### Known issues
- The Terminal, Notes and Snake still live inside the kernel; only the new programs run in user mode. No
  `fork`/`exec`, no pipes, no shared memory, no signals. Output redirection (`>`) does not apply to user programs.
- The kernel's identity map is shared by all processes, so the user window 0x40000000-0x7fffffff cannot also be used
  for devices; there is no NX or SMEP/SMAP yet; processes only run on one core.

## [0.13.0] - 2026-12-21
SATA, NVMe and FAT32 disks.

### Added
- AHCI (SATA) and NVMe disk drivers, a small block layer, and MBR and GPT partition parsing.
- FAT32 with long file names, read and write: files and folders can be created, overwritten, deleted, renamed and
  moved; changes go straight to the disk. Volumes from other systems (a Windows or Linux FAT32 disk) mount as is.
- Volumes appear under `/mnt/<name>` (for example `/mnt/sda1`, `/mnt/nvme0n1p1`) and work with every terminal
  command and the Files app. New commands: `lsblk` (disks, partitions, filesystems) and `mount` (rescan);
  `df` lists mounted volumes with free space; Settings shows the storage summary.

### Known issues
- Polled and one command at a time, so transfers are slow compared with real drivers. FAT32 only (no FAT12/16,
  exFAT or NTFS: those partitions are listed but not mounted). 512-byte-sector disks only. Disks are found at
  boot, so SATA or NVMe disks cannot be hot-plugged; `mount` only re-reads partitions. The filesystem keeps a
  single FAT sector cached, no journal: pulling power mid-write can leave a damaged volume, as with any FAT.
  Tested in QEMU only; real controllers are untested.

## [0.12.0] - 2026-12-21
USB keyboards and mice.

### Added
- xHCI USB host controller driver (`kernel/src/drivers/usb/`): finds the controller on PCI, takes it over from the
  firmware, enumerates devices on the root ports and behind hubs (up to four levels), and hot-plugs and unplugs.
- USB HID boot keyboards (with key repeat, modifiers, Caps Lock and the Super key) and boot mice (buttons, movement,
  scroll wheel), feeding the same input queues as PS/2.
- `lsusb` lists attached devices; Settings shows the USB controller state; the boot splash reports how many USB
  input devices were found.

### Fixed
- The kernel hung at boot on machines without a PS/2 controller (the port read back 0xFF and the keyboard
  controller flush never finished); it now skips the PS/2 mouse setup when there is no controller.

### Known issues
- Polled, not interrupt driven. No USB mass storage, no absolute-position tablets (`usb-tablet`), and only the
  HID boot protocol, so keyboards and mice with unusual report formats may not work. Tested in QEMU only; real
  controllers are untested.

## [0.11.0] - 2026-12-20
A first slice of CSS in the browser.

### Added
- Browser CSS subset (`browser/src/css.rs`): rules from inline `<style>` blocks and `style` attributes, with type, class,
  id, descendant (` `) and child (`>`) selectors, specificity and source order. Supported properties: `color`,
  `background`/`background-color`, `font-size`, `font-weight`, `text-align`, `display: none`, `margin`, `margin-*`,
  `padding-left`. Colours: hex, `rgb()`, and about 40 names. A page with a `body` background gets that background;
  authored colours that would be unreadable against the dark theme are replaced with a readable one.

### Known issues
- No external stylesheets, `@media` rules, pseudo-classes, tables, flexbox, SVG/GIF/WebP images, forms or JavaScript.

## [0.10.0] - 2026-12-20
HTTPS now verifies the server's certificate.

### Added
- HTTPS certificate verification (`net/src/verify.rs`): the chain must reach one of the 113 Mozilla roots embedded
  in `net/src/roots.bin`; every issuer must be a CA allowed to sign; dates, server-auth usage and the site name
  (wildcards, IP addresses) are checked; the handshake signature is verified (ECDSA P-256/P-384, RSA-PSS).
  Certificates are RSA PKCS#1 or ECDSA. `tools/gen_roots.rs` rebuilds the root store.
- `curl -k` skips the certificate check on purpose; the browser has a "Continue anyway" link on its warning page,
  and the status bar says "secure - certificate verified" or "encrypted - certificate NOT verified".
- `vendor/embedded-tls`: embedded-tls 0.19.0 with one patch so a verifier can be written outside the crate.

### Fixed
- RSA-certificate servers now work (the client advertises RSA signature schemes): DuckDuckGo Lite and Mojeek,
  which used to fail the handshake, load.
- Certificates are no longer accepted blindly: the earlier "encrypted - server identity not verified" state is gone.
- The "encrypted" note in the status bar no longer shows on error pages.

## [0.9.0] - 2026-12-20
Four small apps.

### Added
- Four small apps: Calculator (decimals, brackets, keyboard and buttons), Settings (theme switch and system, display
  and network details), Clock (analog clock plus a month calendar), and Viewer (read-only, line numbers, handles
  large files; `view <file>`, and Files opens anything over 64 KiB in it). Launcher entries, icons and
  Ctrl+Alt+C / S / K shortcuts for each.

### Changed
- The launcher lists twelve apps in a taller panel; About no longer calls zOS a hobby system.

## [0.8.0] - 2026-12-20
Browser basics: errors and cancelling no longer leave the browser stuck.

### Added
- Friendly error pages with explanations and links (try again, try without encryption, search for the name,
  start page) for no network, unknown host, timeout, refused connection, TLS handshake failure, redirect loops
  and oversized pages. Failed loads keep their place in the history, so Back works after an error.
- Esc or the stop button (the reload button turns into a cross while loading) cancels a page load; the
  underlying request stops at its next step instead of finishing in the background.
- A browser opened with an address now has the start page behind it, so Back and Esc always have somewhere to go.

### Fixed
- Typing a bare address such as `info.cern.ch` tries `https://` first and falls back to `http://` when the HTTPS
  attempt fails to connect, handshake or answer; the address bar shows the scheme that finally worked.
- Reload replaces the current history entry in place instead of removing it and pushing a copy, which used to
  scramble forward history.

## [0.7.0] - 2026-12-20
Housekeeping: automated checks and release tags. No user-visible changes.

### Added
- GitHub Actions workflow (`.github/workflows/ci.yml`): every pull request and push to `boot` builds the kernel
  and the ISO, boots it headless in QEMU and fails if the screen is blank.
- `tools/smoke.sh`: the boot-and-screenshot check CI runs, usable locally (`./build.sh build && tools/smoke.sh`).
- Release tags `v0.2.0` to `v0.6.0` on the merge commits.

## [0.6.0] - 2026-12-20
Repository reorganisation. No user-visible changes: the single crate became a Cargo workspace.

### Changed
- One crate split into six library crates plus the root `zos` crate: `kernel`, `net`, `gfx`, `wm`, `apps`, `browser`.
  Dependencies only point one way (see `docs/ARCHITECTURE.md`), so the compiler now enforces the layering.
- Three small hooks replace the circular calls: the window manager gets an app factory and a per-frame poll
  callback, and the CPU exception handler calls a registered panic screen.
- The e1000 driver moved into `net`; the shell and network commands moved into `apps`; the version number comes
  from one place (`[workspace.package]`).

### Added
- `docs/ARCHITECTURE.md`: crate map, boot flow, and how to add an app or a driver.

## [0.5.0] - 2026-12-20
**Experimental.** A first web browser. Many sites still fail (see Known issues).

### Added
- Browser app (`browse [url]`, `open browser`, launcher): address bar with search, back / forward / reload,
  clickable links, scrolling, and an `about:home` start page.
- Reader-style HTML rendering: headings, paragraphs, lists, quotes, code blocks, rules, tables as text.
- Images: PNG and JPEG are decoded in the kernel (`zune-png`, `zune-jpeg`) and load in the background;
  direct image URLs open as a picture.

### Known issues
- No JavaScript and no CSS, so most modern sites look like plain text or are empty.
- No SVG, GIF or WebP images.
- Some HTTPS servers fail the TLS handshake (e.g. kernel.org, DuckDuckGo Lite, Mojeek).
- Search uses Marginalia, which can show a one second "wait a moment" page.

## [0.4.0] - 2026-12-20
HTTPS.

### Added
- TLS 1.3 client (`embedded-tls`, AES-128-GCM, software crypto) so `curl https://...` works.
- RNG seeded from RDRAND, the TSC, the RTC and the MAC address.

### Changed
- Boot stack grows from 64 KiB to 1 MiB for the TLS handshake.
- The crypto crates are built with their portable (no SSE) code paths via `.cargo/config.toml`.

### Known issues
- Server certificates are **not verified**: traffic is encrypted but a man-in-the-middle could impersonate a server.
- Only TLS 1.3 with AES-128-GCM and P-256 is offered; servers that need anything else fail the handshake.

## [0.3.0] - 2026-12-20
Networking.

### Added
- PCI bus scan and an Intel e1000 driver (QEMU's default NIC and many real Intel PCI cards).
- TCP/IP via `smoltcp`: DHCP, DNS, TCP and ICMP, driven by a small async executor.
- HTTP/1.1 client with redirects and chunked bodies (plain `http://` only for now).
- Terminal commands: `ifconfig`, `ping`, `nslookup`, `curl` (`-I` headers, `-o file`); Ctrl+C cancels a running command.

## [0.2.0] - 2026-12-20
A ground-up rewrite: zOS is now a graphical desktop OS instead of a VGA text terminal.

### Added
- Native-resolution framebuffer via Multiboot2 (GRUB picks the mode; BIOS + UEFI hybrid ISO), with a
  double-buffered software compositor: anti-aliased rounded shapes, soft shadows, alpha blending,
  24/32 bpp and RGB/BGR framebuffers, 2x scaling on 4K displays.
- Anti-aliased Liberation fonts (via `fontdue`).
- KDE-style window manager: bottom panel (launcher, 4 virtual desktops, task list, tray, clock, show-desktop),
  Breeze-style title bars, draggable and resizable windows, edge snapping, Alt+Space launcher.
- Soft cool-toned dark and light themes with one accent colour (`theme dark|light|toggle`, cross-fades).
- Animations: window open/close, minimize/restore to and from the panel, animated maximize / snap / restore,
  sliding virtual-desktop switch, launcher fade, snap preview fade.
- Keyboard shortcuts: Super tap or Alt+Space = launcher, Alt+Tab, Alt+F4, Alt/Super + arrows to snap and maximize,
  F11, Alt+M, Ctrl+Alt+T/E/N/D, Ctrl+Alt+arrows for desktops, Ctrl+Alt+Shift+arrows to move a window, F1 / Alt+H cheat sheet.
- Plain black desktop with a ghosted zOS wordmark.
- PS/2 mouse driver with scroll wheel; reworked keyboard (arrows, F-keys, Ctrl/Alt/Super).
- Apps: Terminal (history, tab completion, redirects), Files, Notes, System Monitor, Snake, Paint, About.
- Shell with ~40 commands (ls, cat, mkdir, rm, mv, cp, tree, calc, zfetch, theme, sync, `zhelp`, ...).
- In-memory filesystem persisted to an ATA disk (auto-save, restored on boot).
- Free-list heap allocator with coalescing (96 MiB), RTC clock, TSC-based CPU load.
- GDT/TSS with a dedicated double-fault stack, full exception handlers and a kernel panic screen.
- Boot splash with progress, and a cross-fade into the desktop.
- `./build.sh run` uses QEMU's `grab-on-hover` so the mouse is captured when you point at the window.

### Changed
- Boot stub maps 4 GiB (the framebuffer lives above 1 GiB) and passes the Multiboot info pointer.
- `build.sh` builds for `x86_64-unknown-none`, creates a persistent `zos.img` and runs QEMU with KVM when available.

### Removed
- The old VGA text-mode terminal and UI stubs.

## [0.1.2-alpha] - 2026-06-11
### Added
- Implemented `zfetch` command to display system information.
- Added ASCII art for `zOS` in `zfetch`.
- Added CPU identification via `CPUID` instruction.
- Enhanced memory usage reporting.

## [0.1.1-alpha] - 2026-06-11
### Added
- Full-screen scrollable terminal (80x25 characters).
- Color preservation in terminal history buffer.
- Dynamic theme switching (red/blue) with `theme` command.
- Manual scrolling via Page Up and Page Down keys.
- New source directory organization (`drivers/`, `kernel/`, `ui/`).

### Fixed
- Thinner terminal outline using single-line characters.
- Newline handling in terminal write operations.
- UI contrast improvements (yellow welcome text).
- Broken module imports and project build warnings.

## [0.1.0-alpha] - 2026-06-02
### Added
- Initial kernel structure.
- VGA text mode driver.
- Keyboard interrupt support (IDT/PIC).
- Basic command processor.
- Terminal-like UI with prompt and input buffer.
- Support for Shift/Caps Lock.
- Project documentation (README, LICENSE, CHANGELOG).
