import repo from "@/data/repo.json";

export const site = {
  name: "zOS",
  domain: "zosrs.com",
  url: "https://zosrs.com",
  repo: "https://github.com/itszubariel/ZOS",
  tagline: "An operating system, from the first instruction.",
  description:
    "zOS is a hobby operating system written from scratch in Rust: its own kernel, network stack with TLS, window manager, apps and a tiny web browser.",
  version: repo.version,
  stats: repo,
};

export const homeNav = [
  { href: "#boot", label: "Boot" },
  { href: "#layers", label: "Layers" },
  { href: "#inside", label: "Inside" },
  { href: "#rings", label: "Rings" },
  { href: "#paging", label: "Paging" },
  { href: "#cores", label: "Cores" },
  { href: "#screens", label: "Screens" },
  { href: "#try", label: "Try" },
  { href: "#history", label: "History" },
  { href: "#honest", label: "Honest" },
];

export const pageNav = [
  { href: "/", label: "Home" },
  { href: "/docs", label: "Docs" },
  { href: "/packages", label: "Packages" },
  { href: "/status", label: "Status" },
  { href: "/contact", label: "Contact" },
  { href: "https://github.com/itszubariel/ZOS", label: "GitHub", external: true },
];

export const footerGroups = [
  {
    title: "Project",
    links: [
      { href: "/docs", label: "Documentation" },
      { href: "/docs/changelog", label: "Changelog" },
      { href: "/status", label: "Status" },
      { href: "https://github.com/itszubariel/ZOS", label: "GitHub", external: true },
    ],
  },
  {
    title: "Get zOS",
    links: [
      { href: "/download", label: "Download" },
      { href: "/docs/guide", label: "Build it yourself" },
      { href: "/packages", label: "Packages" },
      { href: "/start", label: "Browser start page", external: true },
    ],
  },
  {
    title: "Legal",
    links: [
      { href: "/privacy", label: "Privacy" },
      { href: "/terms", label: "Terms" },
      { href: "/contact", label: "Contact" },
    ],
  },
];
