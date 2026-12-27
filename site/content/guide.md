# Getting started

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

