"""Builds src/table_crafts.rs, the ingredients and recipe ranges behind the crafting preview.

python3 tools/make_crafts.py [items.json recipes.json]   (downloads both when no files are given)
"""
import json, pathlib, re, sys, urllib.request

ITEMS = "https://api.wynncraft.com/v3/item/database?fullResult"
RECIPES = "https://api.wynncraft.com/v3/item/recipe/database?full_result"
PLAIN = {"manaRegen", "manaSteal", "lifeSteal", "poison"}
SKILLS = ("strength", "dexterity", "intelligence", "defence", "agility")
SIDES = ("left", "right", "above", "under", "touching", "notTouching")


def label(key):
    raw = key.startswith("raw") or key.endswith("Raw") or key in PLAIN
    words = re.sub(r"([A-Z])", r" \1", re.sub(r"^raw|Raw$", "", key)).strip()
    return words[0].upper() + words[1:] + ("" if raw else " %")


def clean(name):
    return " ".join("".join(c for c in name if " " <= c <= "~").split())


def span(recipe, key, scale=1):
    found = recipe.get(key) or {}
    ends = sorted((found.get("minimum", 0), found.get("maximum", 0)))
    return ":".join(str(end // scale) for end in ends)


def load(i, url):
    return json.load(open(sys.argv[i]) if len(sys.argv) > i else urllib.request.urlopen(url))


rows = set()
for item in load(1, ITEMS):
    if item["type"] != "ingredient":
        continue
    only, eaten = item["itemOnlyIDs"], item["consumableOnlyIDs"]
    needs, sides = item["requirements"], item["ingredientPositionModifiers"]
    stats = [f"{label(k)}:{v['min']}:{v['max']}" for k, v in sorted((item.get("identifications") or {}).items())]
    rows.add("\t".join(["I", clean(item["displayName"]), str(needs["level"]), ",".join(needs["skills"]),
        str(int(only["durabilityModifier"] / 1000)), str(eaten["duration"]), str(eaten["charges"]),
        ",".join(str(only[f"{skill}Requirement"]) for skill in SKILLS),
        ",".join(str(sides[side]) for side in SIDES), ",".join(stats)]))
for recipe in load(2, RECIPES):
    level = recipe["level"]
    rows.add("\t".join(["R", recipe["type"], recipe["skill"], str(level["minimum"]), str(level["maximum"]),
        span(recipe, "durability", 1000), span(recipe, "healthOrDamage"), span(recipe, "duration"), span(recipe, "basicDuration")]))
out = pathlib.Path(__file__).resolve().parent.parent / "src" / "table_crafts.rs"
out.write_text('r##"' + "\n".join(sorted(rows)) + '\n"##\n')
print(len(rows), "rows,", out.stat().st_size, "bytes")
