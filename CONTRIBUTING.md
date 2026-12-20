# Contributing

zOS is a hobby project, but changes are welcome. This page covers how to build it, how to check a change, and how
commits and pull requests are written here.

## Build
Install Rust (`rustup target add x86_64-unknown-none`), NASM, QEMU, binutils, GRUB and xorriso (see the README).

```bash
./build.sh build   # builds the user programs, the kernel, and zos.iso
./build.sh run     # boot the last build in QEMU
./build.sh all     # build and run
```

`build.sh` builds `user/` first and the kernel embeds those programs, so run it instead of a bare `cargo build`.

## Test
There is no unit-test harness for a bare-metal kernel, so changes are checked by booting:

```bash
tools/smoke.sh smoke   # headless boot, screenshot, fails on a blank screen (CI runs this)
```

For a change that touches hardware or a feature, also boot it in QEMU with the matching device and try it by hand:

| Area | QEMU arguments |
| --- | --- |
| Network cards | `-nic user,model=e1000` (default), `-nic user,model=rtl8139`, `-device virtio-net-pci,netdev=n0,disable-modern=on -netdev user,id=n0` |
| USB | `-machine pc,i8042=off -device qemu-xhci,id=xhci -device usb-kbd,bus=xhci.0 -device usb-mouse,bus=xhci.0` |
| SATA / NVMe | `-drive file=d.img,if=none,id=d1,format=raw -device ich9-ahci,id=ahci -device ide-hd,drive=d1,bus=ahci.0` or `-device nvme,drive=d1,serial=zos` |
| Sound | `-audiodev wav,id=a0,path=out.wav -device AC97,audiodev=a0` (record to a file and inspect it) |
| Several cores | `-smp 4` |

The build must have no new compiler errors, and the smoke test must pass.

## The website and packages
The website is in `site/` (Node 20 or newer):

```bash
cd site
npm install
npm run dev     # http://localhost:3000, with wiki.localhost:3000, dl.localhost:3000 and pkg.localhost:3000 for the subdomains
npm run build   # production build, type-checks and lints the pages
```

`npm run dev` and `npm run build` first copy the docs and screenshots from the repository into `site/` (`npm run sync`),
so edit `docs/` and the README, not `site/content/`. The design rules are in `site/DESIGN.md`.

Packages for the `pkg` command are made by `tools/mkpkg.py` after `./build.sh build`. It rewrites
`site/public/pkg/`, so commit the result when a package changes. To try `pkg` without the internet, serve
`site/public` with `python3 -m http.server 8766`, boot QEMU with the default user-mode network, and run
`pkg repo http://10.0.2.2:8766/pkg` in the terminal.

## Commits and pull requests
- One logical change per commit, one file per commit where that is natural. A file that holds several separate changes
  can be split into several commits at function boundaries; only the tip of a branch has to build.
- Subject line only, in the form `type(scope): what it does`, lower case, no full stop. Types: `feat`, `fix`,
  `refactor`, `docs`, `chore`. Examples: `fix(kernel): stop the keyboard IRQ handler spinning on a floating PS/2 port`,
  `feat(apps): add the lsusb command`.
- Branches are named the same way (`feat/usb`, `fix/browser-basics`, `docs/project`) and each one is a release: bump
  `version` in `Cargo.toml`, add a section to `CHANGELOG.md` with a "Known issues" list that says honestly what is
  untested or missing, and tag the merge commit `vX.Y.Z`.
- Pull request text: a short summary, what is in it, and known limits.

## Style
- The code carries no comments. Explain a design in `docs/ARCHITECTURE.md` or in the pull request instead, and keep
  names clear enough to read without them.
- `no_std` everywhere in the kernel crates; the target has no SSE, so no floating point.
- Prefer small, polled drivers over clever ones, and say in the changelog what a driver does not support.
