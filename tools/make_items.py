"""Builds src/items.tsv from Wynncraft's public item API.

python3 tools/make_items.py [database.json]   (downloads it when no file is given)
"""
import json, pathlib, re, sys, urllib.request

URL = "https://api.wynncraft.com/v3/item/database?fullResult"
LABELS = {"lootBonus": "loot", "criticalDamageBonus": "criticaldamage"}
SPELL = {"1st": "spellcost1", "2nd": "spellcost2", "3rd": "spellcost3", "4th": "spellcost4"}


def stat(key):
    raw = key.startswith("raw") or key.endswith("Raw")
    name = re.sub(r"^raw|Raw$", "", key)
    spell = SPELL.get(name[:3]) if name.endswith("SpellCost") else None
    return spell or LABELS.get(key) or name.lower(), raw


def clean(name):
    return " ".join("".join(c for c in name if " " <= c <= "~").split())


if len(sys.argv) > 1:
    items = json.load(open(sys.argv[1]))
else:
    items = json.load(urllib.request.urlopen(URL))
rows = set()
for item in items:
    if item["type"] == "ingredient":
        continue
    stats = []
    for key, v in sorted((item.get("identifications") or {}).items()):
        if isinstance(v, dict) and v["min"] != v["max"]:
            label, raw = stat(key)
            stats.append(f"{label}:{'r' if raw else 'p'}:{v['min']}:{v['max']}")
    if stats:
        rows.add(clean(item["displayName"]) + "\t" + ",".join(stats))
out = pathlib.Path(__file__).resolve().parent.parent / "src" / "items.tsv"
out.write_text("\n".join(sorted(rows, key=lambda r: r.split("\t")[0].encode())) + "\n")
print(len(rows), "items,", out.stat().st_size, "bytes")
