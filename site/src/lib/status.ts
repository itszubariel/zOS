import { createClient } from "redis";

export type Probe = { key: string; name: string; what: string; url: string };

const base = "https://zosrs.com";

export const probes: Probe[] = [
  { key: "latest", name: "/api/latest", what: "Latest version, asked by the zOS update check", url: `${base}/api/latest` },
  { key: "motd", name: "/api/motd", what: "Message of the day, printed by the motd command", url: `${base}/api/motd` },
  { key: "index", name: "/pkg/index.json", what: "Package index used by pkg", url: `${base}/pkg/index.json` },
  { key: "sig", name: "/pkg/index.json.sig", what: "Ed25519 signature that zOS checks the index against", url: `${base}/pkg/index.json.sig` },
  { key: "start", name: "/start", what: "Start page written for the zOS browser", url: `${base}/start` },
  { key: "pkgd", name: "pkg.zosrs.com", what: "Package host", url: "https://pkg.zosrs.com/" },
  { key: "dl", name: "dl.zosrs.com", what: "Download host", url: "https://dl.zosrs.com/" },
  { key: "wiki", name: "wiki.zosrs.com", what: "Wiki", url: "https://wiki.zosrs.com/" },
];

export const KEEP = 8640;
export const DAYS = 30;

export type Sample = { t: number; ok: 0 | 1; ms: number };

function make() {
  return createClient({ url: process.env.REDIS_URL, socket: { connectTimeout: 5000, reconnectStrategy: false } });
}

type Client = ReturnType<typeof make>;
let client: Client | null = null;
let connecting: Promise<Client> | null = null;

export function configured() {
  return Boolean(process.env.REDIS_URL);
}

export async function redis(): Promise<Client> {
  if (client?.isReady) return client;
  if (!connecting) {
    const c = make();
    c.on("error", () => {});
    connecting = c
      .connect()
      .then((): Client => {
        client = c;
        return c;
      })
      .finally(() => {
        connecting = null;
      });
  }
  return connecting;
}

export const listKey = (k: string) => `zos:status:${k}`;
