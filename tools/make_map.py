"""Builds the map's textures and tables from Wynntils' open data and Wynncraft's public API.

python3 -I tools/make_map.py CACHE_DIR   (needs Pillow; downloads only what CACHE_DIR lacks)

Map tiles and tables: github.com/Wynntils/Static-Storage (MIT).
Icons, pointers and borders: github.com/Wynntils/Wynntils (LGPL-3.0).
Quests and territories: api.wynncraft.com.
"""
import json, pathlib, sys, urllib.parse, urllib.request
from PIL import Image

STORAGE = "https://raw.githubusercontent.com/Wynntils/Static-Storage/main/"
WYNNTILS = "https://raw.githubusercontent.com/Wynntils/Wynntils/main/common/src/main/resources/assets/wynntils/textures/"
API = "https://api.wynncraft.com/v3/"
SHEET = 256
OVERVIEW_SCALE = 4

cache = pathlib.Path(sys.argv[1])
cache.mkdir(parents=True, exist_ok=True)
root = pathlib.Path(__file__).resolve().parent.parent
src = root / "src"
textures = root / "assets/wynncraft_all_in_one/textures"

POINTERS = {"arrow": (10, 8, 0), "cursor": (8, 7, 8), "narrow": (8, 8, 15), "round": (8, 8, 23),
            "straight": (6, 8, 31), "triangle": (8, 6, 39)}
SERVICES = {
    "Alchemism Station": "alchemist_station", "Armour Merchant": "armor_merchant",
    "Armouring Station": "armoring_station", "Seaskipper": "seaskipper", "Fast Travel": "fast_travel",
}
COMBAT = {"Raids": "raid_entrance", "Dungeons": "dungeon_entrance", "Rune Shrines": "shrine",
          "Boss Altars": "boss_altar", "Grind Spots": "grind_spot", "Lootrun Camps": "lootrun_camp",
          "Time Trials": "activities/time_trial_icon"}
PROFESSIONS = ["mining", "woodcutting", "farming", "fishing"]
# The waypoint icons to choose from come first, in Wynntils' order.
ICONS = ["flag", "diamond", "fireball", "sign", "star", "wall", "chest_t1", "chest_t2", "chest_t3",
         "chest_t4", "farming", "fishing", "mining", "woodcutting", "waypoint", "pointer", "cave",
         "activities/quest_icon", "activities/mini_quest_icon", "generic/add_icon",
         "generic/waypoint_focus_icon", "generic/share_icon", "generic/waypoint_manager_icon",
         "generic/tool", "generic/defense_filter_icon", "generic/help_icon"]


def get(url):
    path = cache / urllib.parse.quote(url.split("://")[1], safe="")
    if not path.exists():
        request = urllib.request.Request(url, headers={"User-Agent": "make-map/1"})
        path.write_bytes(urllib.request.urlopen(request, timeout=60).read())
    return path


def load(url):
    return json.loads(get(url).read_text())


def ascii_name(text):
    return " ".join("".join(c for c in text if " " <= c <= "~").split())


def write(name, rows):
    text = "".join("\t".join(map(str, r)) + "\n" for r in rows)
    # A native package carries only .rs files, so tables are Rust text.
    (src / f"table_{name}.rs").write_text(f'pub const DATA: &str = r##"{text}"##;\n')
    print(name, len(rows))


icons = list(ICONS)


def icon(name):
    if name not in icons:
        icons.append(name)
    return name.split("/")[-1]


markers = set()
for group in load(STORAGE + "Data-Storage/services_crowdsourced.json") + \
        load(STORAGE + "Data-Storage/services_missing.json"):
    name = group["type"]
    image = icon(SERVICES.get(name, name.lower().replace(" ", "_")))
    kind = "travel" if name in ("Fast Travel", "Seaskipper", "Housing Balloon") else "service"
    for at in group["locations"]:
        markers.add((kind, image, at["x"], at["y"], at["z"], 0, name))
for group in load(STORAGE + "Data-Storage/combat_locations.json"):
    if group["type"] in COMBAT:
        for place in group["locations"]:
            at = place["coordinates"]
            markers.add(("combat", icon(COMBAT[group["type"]]), at["x"], at["y"], at["z"], 0,
                         ascii_name(place["name"])))
for cave in load(STORAGE + "Reference/caves.json"):
    at = cave["location"]
    markers.add(("cave", "cave", at["x"], at["y"], at["z"], cave["requirements"], ascii_name(cave["name"])))
levels = {ascii_name(q["displayName"]): q["level"] for q in load(STORAGE + "Reference/quests.json").values()}
quests = 0
for m in load(API + "map/locations/markers"):
    kind = {"Content_Quest": "quest", "Content_Miniquest": "miniquest"}.get(m["icon"].removesuffix(".png"))
    name = ascii_name(m["name"])
    if kind and name:
        image = "quest_icon" if kind == "quest" else "mini_quest_icon"
        markers.add((kind, image, m["x"], m["y"], m["z"], levels.get(name, 0), name))
        quests += name in levels
write("markers", sorted(markers))
print("quests with a level:", quests)

write("ships", [(s["startX"], s["startZ"], s["endX"], s["endZ"], s["combatLevel"], s["destination"])
                for s in load(STORAGE + "Data-Storage/seaskipper_destinations.json")])

places = load(STORAGE + "Reference/places.json")
if isinstance(places, dict):
    places = places["labels"]
write("places", sorted((p["layer"], str(p.get("level") or ""), p["x"], p["z"], ascii_name(p["name"])) for p in places))

profession = {}
for f in load(STORAGE + "Reference/gathering_node_mapfeatures.json"):
    at = f["location"]
    profession[at["x"], at["y"], at["z"]] = f["categoryId"].split(":")[2]
nodes = {}
for n in load(STORAGE + "Reference/gathering_nodes.json"):
    at = n["x"], n["y"], n["z"]
    job = profession.get(at) or ("mining" if n["type"] != "NODE" else None)
    assert job in PROFESSIONS, (n, job)
    key = PROFESSIONS.index(job), n["level"], n["resource"].capitalize()
    nodes.setdefault(key, set()).add((n["x"], n["z"]))
write("nodes", [(PROFESSIONS[job], level, name, " ".join(f"{x},{z}" for x, z in sorted(at)))
                    for (job, level, name), at in sorted(nodes.items())])

rows = []
for name, t in sorted(load(API + "guild/list/territory").items()):
    (x1, z1), (x2, z2) = t["location"]["start"], t["location"]["end"]
    made = {r["type"]: r["generation"] for r in t["resources"]}
    kinds = [k.lower() for k in ("ORE", "WOOD", "CROP", "FISH") if made.get(k)]
    rows.append((min(x1, x2), min(z1, z2), max(x1, x2), max(z1, z2), ",".join(kinds) or "emerald",
                 ascii_name(name), "|".join(map(ascii_name, t["links"]))))
write("territories", rows)

sheet, table = Image.new("RGBA", (SHEET, SHEET)), []
pictures = []
for name in icons:
    path = name if "/" in name else "map/" + name
    pictures.append((name.split("/")[-1], Image.open(get(f"{WYNNTILS}icons/{path}.png")).convert("RGBA")))
pointers = Image.open(get(WYNNTILS + "map/map_components/map_pointers.png")).convert("RGBA")
for name, (w, h, top) in POINTERS.items():
    pictures.append(("pointer_" + name, pointers.crop((0, top, w, top + h))))
x = y = row = 0
for name, picture in pictures:
    w, h = picture.size
    if x + w > SHEET:
        x, y, row = 0, y + row + 1, 0
    assert y + h <= SHEET
    sheet.paste(picture, (x, y))
    table.append((name, x, y, w, h))
    x, row = x + w + 1, max(row, h)
sheet.save(textures / "icons.png", optimize=True)
write("icons", table)
for border in ("gilded", "paper", "wynn"):
    (textures / f"border_{border}.png").write_bytes(
        get(f"{WYNNTILS}map/map_borders/{border}_map_textures.png").read_bytes())
(textures / "border_full.png").write_bytes(get(WYNNTILS + "map/map_borders/full_map_border.png").read_bytes())

rows = []
overview = Image.new("RGB", (4608 // OVERVIEW_SCALE, 6144 // OVERVIEW_SCALE))
for i, tile in enumerate(load(STORAGE + "Reference/maps.json")):
    path = get(STORAGE + tile["path"])
    w, h = tile["x2"] - tile["x1"] + 1, tile["z2"] - tile["z1"] + 1
    picture = Image.open(path)
    assert picture.size == (w, h), tile
    (textures / f"map/{i}.png").write_bytes(path.read_bytes())
    rows.append((tile["x1"], tile["z1"], w, h, ascii_name(tile["name"])))
    if tile["name"].startswith("Main "):
        small = picture.convert("RGBA").resize((w // OVERVIEW_SCALE, h // OVERVIEW_SCALE), Image.BOX)
        corner = (tile["x1"] + 2560) // OVERVIEW_SCALE, (tile["z1"] + 6144) // OVERVIEW_SCALE
        overview.paste(small, corner, small)
overview.quantize(256).save(textures / "map/overview.png", optimize=True)
(textures / "map/overview.png.mcmeta").write_text('{"texture":{"blur":true,"clamp":true}}\n')
write("tiles", rows)
