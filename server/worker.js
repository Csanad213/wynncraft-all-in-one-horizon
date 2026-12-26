// Passes mana between party members who play with the mod. Nothing is written down: a value is
// kept in memory for 15 seconds, under a code made of the two players' names.
import { Prices } from "./prices.js";
export { Prices };

const KEEP = 15_000;
const MOST = 50_000;
const PARTY = 9;

export function codes(text) {
  const list = (text ?? "").split(",").filter(Boolean);
  return list.length <= PARTY && list.every((code) => /^[0-9a-f]{16}$/.test(code)) ? list : null;
}

export function answer(kept, url, now) {
  const { searchParams: asked } = new URL(url);
  const [to, from] = [codes(asked.get("to")), codes(asked.get("from"))];
  const mana = /^(\d{1,5}),(\d{1,5})$/.exec(asked.get("m") ?? "");
  if (!to || !from || (to.length && !mana)) return null;
  if (kept.size > MOST) {
    for (const [code, value] of kept) if (value.until <= now) kept.delete(code);
    if (kept.size > MOST) kept.clear();
  }
  for (const code of to) kept.set(code, { mana: [Number(mana[1]), Number(mana[2])], until: now + KEEP });
  const found = {};
  for (const code of from) {
    const value = kept.get(code);
    if (value && value.until > now) found[code] = value.mana;
  }
  return found;
}

const reply = (body, status = 200) => Response.json(body, { status, headers: { "cache-control": "no-store" } });

export class Parties {
  kept = new Map();
  async fetch(request) {
    const found = answer(this.kept, request.url, Date.now());
    return found ? reply(found) : reply({}, 400);
  }
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (request.method === "GET" && ["/v1/prices", "/v1/saw"].includes(url.pathname) && url.search.length <= 6000) {
      return env.PRICES.get(env.PRICES.idFromName("all")).fetch(request);
    }
    if (request.method !== "GET" || url.pathname !== "/v1" || url.search.length > 500) return reply({}, 404);
    return env.PARTIES.get(env.PARTIES.idFromName("all")).fetch(request);
  },
};
