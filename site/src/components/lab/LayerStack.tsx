"use client";

import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "@/lib/hooks";

const LAYERS = [
  { name: "Hardware", tag: "x86_64 / QEMU", text: "A 64-bit CPU with several cores, RAM, a framebuffer, a keyboard and mouse, disks and a network card. zOS is written for this and nothing else." },
  { name: "Boot", tag: "GRUB, boot.s", text: "GRUB loads the image through Multiboot2. Assembly in boot.s builds the first page tables, enters long mode and calls into Rust." },
  { name: "Kernel", tag: "crate: kernel", text: "Physical and virtual memory, the heap, interrupts, the scheduler, system calls and the ELF loader. Ring 0, no libc, no std." },
  { name: "Drivers", tag: "PCI, USB, disks, audio", text: "xHCI USB, AHCI and NVMe storage, e1000, RTL8139 and virtio network cards, the AC'97 sound card, all inside the kernel crate." },
  { name: "Network", tag: "crate: net", text: "ARP, IPv4, IPv6, DHCP, DNS, TCP, HTTP and TLS 1.3 and 1.2 with real certificate verification against 113 built-in roots." },
  { name: "Graphics", tag: "crate: gfx", text: "A software renderer: the framebuffer, bitmap fonts, shapes, shadows and PNG and JPEG decoders. No GPU involved." },
  { name: "Window manager", tag: "crate: wm", text: "Windows, workspaces, the panel and launcher, themes, and the event loop that never returns." },
  { name: "Apps", tag: "crates: apps, browser", text: "Thirteen apps and an experimental browser, plus a shell with a package manager that installs programs over HTTPS." },
];

export function LayerStack() {
  const section = useRef<HTMLElement>(null);
  const [p, setP] = useState(1);
  const reduced = useReducedMotion();

  useEffect(() => {
    if (reduced) return;
    let raf = 0;
    const update = () => {
      raf = 0;
      const el = section.current;
      if (!el) return;
      const span = el.offsetHeight - window.innerHeight;
      setP(Math.min(1, Math.max(0, -el.getBoundingClientRect().top / span)));
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener("scroll", on, { passive: true });
    window.addEventListener("resize", on);
    return () => {
      window.removeEventListener("scroll", on);
      window.removeEventListener("resize", on);
    };
  }, [reduced]);

  const n = LAYERS.length;
  const active = Math.min(n - 1, Math.floor(p * n * 0.999));
  const built = reduced ? n : Math.min(n, Math.floor(p * n * 1.15) + 1);

  return (
    <section ref={section} id="layers" data-stops={reduced ? undefined : "0.0625,0.1875,0.3125,0.4375,0.5625,0.6875,0.8125,0.9375"} className="relative border-b border-line" style={{ height: reduced ? "auto" : "620vh" }}>
      <div className={reduced ? "py-20" : "sticky top-16 flex h-[calc(100svh-4rem)] items-center"}>
        <div className="mx-auto grid w-full max-w-[1200px] items-center gap-6 px-4 sm:px-6 lg:grid-cols-2">
          <div className="relative mx-auto h-[300px] w-full max-w-[520px] sm:h-[460px]" style={{ perspective: "1600px" }} aria-hidden="true">
            <div className="absolute left-1/2 top-1/2" style={{ transform: "translate(-50%, -34%) rotateX(62deg) rotateZ(-38deg)", transformStyle: "preserve-3d" }}>
              {LAYERS.map((l, i) => {
                const on = i < built;
                const isActive = i === active;
                const lift = i * 40 + (isActive ? 26 : 0);
                return (
                  <div
                    key={l.name}
                    className="absolute left-1/2 top-1/2 flex items-end justify-start border-2 font-mono text-[12px] [box-shadow:6px_6px_0_0_color-mix(in_srgb,var(--c-accent)_12%,transparent)] transition-all duration-700 ease-out"
                    style={{
                      width: 250,
                      height: 250,
                      marginLeft: -125,
                      marginTop: -125,
                      transform: `translateZ(${on ? lift : lift - 260}px)`,
                      opacity: on ? 1 : 0,
                      borderColor: isActive ? "var(--c-pink)" : "var(--c-line-strong)",
                      background: isActive ? "color-mix(in srgb, var(--c-pink) 30%, var(--c-canvas))" : "color-mix(in srgb, var(--c-surface) 92%, transparent)",
                      color: isActive ? "var(--c-fg)" : "var(--c-muted)",
                                          }}
                  >
                    <span className="p-2.5">
                      {l.name}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="min-h-[260px]">
            <p className="font-mono text-[12px] text-pink">
              layer {String(active + 1).padStart(2, "0")} / {String(n).padStart(2, "0")}
            </p>
            {reduced ? (
              <ul className="mt-4 space-y-6">
                {LAYERS.map((l) => (
                  <li key={l.name}>
                    <h3 className="font-display text-3xl font-extrabold tracking-[-0.03em]">{l.name}</h3>
                    <p className="mt-1 font-mono text-[12px] text-accent">{l.tag}</p>
                    <p className="mt-2 text-muted">{l.text}</p>
                  </li>
                ))}
              </ul>
            ) : (
              <div key={active} className="rise">
                <h2 className="mt-3 font-display text-[clamp(2.2rem,5vw,4rem)] font-extrabold leading-[1.02] tracking-[-0.035em]">{LAYERS[active].name}</h2>
                <p className="mt-3 inline-block border border-line-strong px-2.5 py-1 font-mono text-[12px] text-accent">{LAYERS[active].tag}</p>
                <p className="mt-5 max-w-md text-[17px] leading-relaxed text-muted">{LAYERS[active].text}</p>
              </div>
            )}
            <div className="mt-8 flex gap-1.5" aria-hidden="true">
              {LAYERS.map((l, i) => (
                <span key={l.name} className={`h-2 flex-1 transition-colors ${i < active ? "bg-accent" : i === active ? "bg-pink" : "bg-line"}`} />
              ))}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
