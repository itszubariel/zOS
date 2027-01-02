import { BootIntro } from "@/components/BootIntro";
import { HeroSection } from "@/components/home/HeroSection";
import { HomeBottom } from "@/components/home/HomeBottom";
import { StatsStrip } from "@/components/home/StatsStrip";
import { AddressRail } from "@/components/lab/AddressRail";
import { BootScroll } from "@/components/lab/BootScroll";
import { LayerStack } from "@/components/lab/LayerStack";
import { Panic } from "@/components/lab/Panic";
import { releases } from "@/lib/content";
import { site } from "@/lib/site";

const works = [
  "Boots from an ISO in QEMU on x86_64",
  "A graphical desktop with thirteen apps",
  "DHCP, DNS, IPv4 and IPv6, HTTPS (TLS 1.3 and 1.2) with verified certificates",
  "Programs in user mode with memory protection",
  "Every CPU core starts and can run parallel jobs",
  "Sound through an AC'97 card",
  "Installing packages with verified hashes",
];

const notYet = [
  "Real hardware: USB, SATA, NVMe and sound have only run in QEMU",
  "The browser has no JavaScript and only simple layouts",
  "Terminal, Notes and Snake still run inside the kernel",
  "Intel HD Audio, which most real PCs use, is missing",
  "The desktop itself runs on one core",
  "Packages come from one server and one signing key",
];

export default function Home() {
  const timeline = releases().slice(0, 10);

  return (
    <>
      <BootIntro version={site.version} />
      <AddressRail />
      <Panic version={site.version} />

      <HeroSection />

      <StatsStrip />

      <BootScroll />

      <LayerStack />

      <HomeBottom timeline={timeline} works={works} notYet={notYet} />
    </>
  );
}
