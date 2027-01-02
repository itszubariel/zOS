import type { Metadata, Viewport } from "next";
import { Bricolage_Grotesque, Geist, Geist_Mono } from "next/font/google";
import "./globals.css";
import { Nav } from "@/components/Nav";
import { ShutdownFooter } from "@/components/lab/ShutdownFooter";
import { ScrollProgress } from "@/components/ScrollProgress";
import { PixelTrail } from "@/components/ui/PixelTrail";
import { SmoothScroll } from "@/components/ui/SmoothScroll";
import { site } from "@/lib/site";

const geistSans = Geist({ variable: "--font-geist-sans", subsets: ["latin"] });
const display = Bricolage_Grotesque({
  variable: "--font-display",
  subsets: ["latin"],
  axes: ["opsz", "wdth"],
  display: "swap",
});
const geistMono = Geist_Mono({ variable: "--font-geist-mono", subsets: ["latin"] });

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  title: { default: "zOS - an operating system written in Rust", template: "%s - zOS" },
  description: site.description,
  openGraph: {
    title: "zOS - an operating system written in Rust",
    description: site.description,
    url: site.url,
    siteName: "zOS",
    images: [{ url: "/screens/desk-hd.png", width: 1440, height: 810 }],
    type: "website",
  },
  twitter: { card: "summary_large_image", title: "zOS", description: site.description, images: ["/screens/desk-hd.png"] },
};

export const viewport: Viewport = {
  themeColor: "#07080b",
  colorScheme: "dark light",
};

const themeScript = `try{var q=new URLSearchParams(location.search).get("theme");var t=q||localStorage.getItem("zos-theme");document.documentElement.dataset.theme=t==="light"?"light":"dark";document.documentElement.dataset.js="1";if(sessionStorage.getItem("zos-booted")||location.search.indexOf("nointro")>-1)document.documentElement.dataset.booted="1"}catch(e){document.documentElement.dataset.theme="dark"}`;

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" data-theme="dark" suppressHydrationWarning className={`${geistSans.variable} ${geistMono.variable} ${display.variable}`}>
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeScript }} />
        <noscript>
          <style>{".reveal{opacity:1!important;transform:none!important}.boot{display:none!important}"}</style>
        </noscript>
      </head>
      <body suppressHydrationWarning className="flex min-h-screen flex-col">
        <a
          href="#main" data-native
          className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-50 focus:pix focus:bg-primary focus:px-3 focus:py-2 focus:text-on-primary"
        >
          Skip to content
        </a>
        <SmoothScroll />
        <PixelTrail />
        <ScrollProgress />
        <Nav />
        <main id="main" className="flex-1">
          {children}
        </main>
        <ShutdownFooter />
      </body>
    </html>
  );
}
