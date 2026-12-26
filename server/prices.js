// Shares what players of the mod saw things cost in Wynncraft's trade market. One price is kept
// per item and sender for two weeks; everyone gets the middle one of the latest few.
const DAY = 86_400_000;
const KEEP_DAYS = 14;
const LATEST = 7;
const REBUILD = 30 * 60_000;
const MOST_LISTED = 12_000;
// Cloudflare's free plan writes 100,000 rows a day for all objects of the account together, and
// past that the party server would stop as well.
const MOST_WRITES = 50_000;
const MOST_FROM_ONE = 3_000;
const MOST_AT_ONCE = 40;

export function seen(text) {
  const list = (text ?? "").split("|").map((one) => one.split("~"));
  const good = ([name, price, ...rest]) =>
    !rest.length && /^[A-Za-z0-9][A-Za-z0-9 '.,:!?()[\]\/&+-]{1,59}$/.test(name) && /^[1-9]\d{0,9}$/.test(price ?? "");
  return list.length <= MOST_AT_ONCE && list.every(good) ? list.map(([name, price]) => [name, Number(price)]) : null;
}

/// Rows are `{name, price, day}`, the newest first.
export function middle(rows) {
  const by = new Map();
  for (const { name, price, day } of rows) {
    const one = by.get(name) ?? { prices: [], day };
    if (one.prices.length < LATEST) one.prices.push(price);
    by.set(name, one);
  }
  const list = [...by].slice(0, MOST_LISTED).map(([name, { prices, day }]) => {
    prices.sort((a, b) => a - b);
    return [name, [prices[(prices.length - 1) >> 1], day]];
  });
  return Object.fromEntries(list);
}

/// An IPv6 connection owns a whole /64.
export function network(address) {
  if (!address.includes(":")) return address;
  const [head, tail] = address.split("::");
  const left = head.split(":").filter(Boolean);
  const right = tail === undefined ? [] : tail.split(":").filter(Boolean);
  const zeros = tail === undefined ? 0 : 8 - left.length - right.length;
  return [...left, ...Array(Math.max(zeros, 0)).fill("0"), ...right].slice(0, 4).join(":");
}

async function sender(secret, address) {
  const data = new TextEncoder().encode(`${secret} ${network(address)}`);
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", data));
  return [...hash.slice(0, 8)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

export class Prices {
  constructor(state) {
    this.sql = state.storage.sql;
    this.sql.exec(`CREATE TABLE IF NOT EXISTS seen (name TEXT, sender TEXT, price INTEGER, day INTEGER, PRIMARY KEY (name, sender)) WITHOUT ROWID;
      CREATE TABLE IF NOT EXISTS spent (sender TEXT PRIMARY KEY, day INTEGER, rows INTEGER) WITHOUT ROWID;
      CREATE TABLE IF NOT EXISTS kept (key TEXT PRIMARY KEY, at INTEGER, value TEXT) WITHOUT ROWID;`);
    this.secret = this.kept("secret")?.value;
    if (!this.secret) this.keep("secret", 0, (this.secret = crypto.randomUUID()));
  }
  kept(key) {
    return this.sql.exec("SELECT at, value FROM kept WHERE key = ?", key).toArray()[0];
  }
  keep(key, at, value) {
    this.sql.exec("INSERT OR REPLACE INTO kept VALUES (?, ?, ?)", key, at, value);
  }
  spend(who, day, rows, most) {
    const old = this.sql.exec("SELECT rows FROM spent WHERE sender = ? AND day = ?", who, day).toArray()[0]?.rows ?? 0;
    if (old + rows > most) return false;
    this.sql.exec("INSERT OR REPLACE INTO spent VALUES (?, ?, ?)", who, day, old + rows);
    return true;
  }
  list(now) {
    const old = this.kept("list");
    if (old && old.value !== "{}" && now - old.at < REBUILD) return old.value;
    const oldest = Math.floor(now / DAY) - KEEP_DAYS;
    this.sql.exec("DELETE FROM seen WHERE day < ?", oldest);
    this.sql.exec("DELETE FROM spent WHERE day < ?", oldest + KEEP_DAYS);
    const value = JSON.stringify(middle(this.sql.exec("SELECT name, price, day FROM seen ORDER BY day DESC")));
    this.keep("list", now, value);
    return value;
  }
  async fetch(request) {
    const url = new URL(request.url);
    const now = Date.now();
    if (url.pathname === "/v1/prices") return new Response(this.list(now), { headers: { "content-type": "application/json" } });
    const items = seen(url.searchParams.get("i"));
    if (!items) return Response.json({}, { status: 400 });
    const day = Math.floor(now / DAY);
    const who = await sender(this.secret, request.headers.get("cf-connecting-ip") ?? "");
    const rows = items.length + 2;
    if (!this.spend(who, day, rows, MOST_FROM_ONE) || !this.spend("all", day, rows, MOST_WRITES)) return Response.json({}, { status: 429 });
    for (const [name, price] of items) this.sql.exec("INSERT OR REPLACE INTO seen VALUES (?, ?, ?, ?)", name, who, price, day);
    return Response.json({ ok: items.length });
  }
}
