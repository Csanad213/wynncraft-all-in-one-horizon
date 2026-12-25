# Wynntils for Horizon (unofficial)

[Wynntils](https://github.com/Wynntils/Wynntils) features for [Wynncraft](https://wynncraft.com) as a mod for Horizon, the Minecraft client written in Rust. Not made or supported by the Wynntils team.

## Features

- Map and minimap with quests, services, caves, gathering nodes and guild territories
- Waypoints: editor, manager, markers in the world, waypoints for loot chests
- Follows the quest Wynncraft tracks in the sidebar
- Party menu
- Health and mana bars, effect timers
- Overlays: class bars, war tower, totem, bomb and stopwatch timers, combat XP, red edge at low health
- Chat: coordinates you can click, your name highlighted, short notices, death coordinates, prices such as `2stx 5le`
- Healing potions are held back while your health is high
- Item rolls: percentages, ranges, reroll chances; what unidentified items can be
- Compare items side by side
- Sorted ingredient pouch, tooltips shrunk to fit the screen
- Inventory: tiers, charges and uses on icons, locked slots, favourites, emerald count, search box in banks and lists
- One-press spell keys, one spell per press

[PORT.md](PORT.md) lists what has been checked on Wynncraft and what is still assumed.

## Keys

| Key | Does |
|---|---|
| M | Map and menu |
| N | New waypoint where you stand |
| K | Party menu |
| Z X V R | Spells 1 to 4 |
| H | In a menu: lock the slot under the mouse, so its item can't be dropped |
| J | In a menu: mark the item under the mouse as a favourite |
| C | On an item, held: compare it with what you wear |
| V | On an item: pick it for comparing |
| Shift | In a menu, held: stat ranges, emerald totals |
| Ctrl | In a menu, held: chances of the best, a better and a worse reroll; item levels |
| Shift + Ctrl | On an item, held: hidden rolls |
| Enter | In the search box: next page |

All of them can be changed under Settings in the menu.

## Build

Needs `cargo-horizon-mod` and Horizon build `ee172b7`.

```sh
cargo test
cargo horizon-mod build --wasm
```

Copy `target/horizon-mod/wynntils_horizon.hmod` into the `horizon-mods` folder of your Horizon instance.

## Licence

LGPL-3.0-only, see [LICENSE-LGPL-3.0](LICENSE-LGPL-3.0) and [LICENSE-GPL-3.0](LICENSE-GPL-3.0). The map, waypoints, party menu, inventory and tooltip features are ported from Wynntils (LGPL-3.0); map data comes from [Static-Storage](https://github.com/Wynntils/Static-Storage) ([MIT](LICENSE-Static-Storage-MIT)). Details are in [notice.txt](assets/wynntils_horizon/notice.txt).
