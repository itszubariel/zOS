# zOS architecture

zOS builds as a Cargo workspace. Everything is `no_std`; the root crate `zos` is a static library that GRUB's
Multiboot2 stub (`boot/boot.s`) links against and jumps into (`kernel_main`).

## Crates

```
zos (src/)  entry point, boot splash, panic screen, hook wiring
 |- browser    HTML parser, PNG/JPEG decode, page layout, the Browser app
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
- **A shell command:** add it to `COMMANDS` and the `match` in `apps/src/shell.rs`.

## Building
`./build.sh build` runs `cargo build --release --target x86_64-unknown-none`, links `libzos.a` with the boot stub
using `linker.ld`, and makes a GRUB ISO. `.cargo/config.toml` holds the target, the linker script and the
software-crypto cfg flags (the target has no SSE).

## Tools
`tools/gen_font.rs` rebuilds `gfx/src/font.bin`, the 8x16 bitmap font the panic screen draws with (it must work
without the heap, so it avoids `fontdue`). Compile and run it with the host toolchain:
`rustc -O tools/gen_font.rs -o /tmp/gen_font && /tmp/gen_font [font.psfu.gz] [output]`. It needs `gzip` on the PATH.
