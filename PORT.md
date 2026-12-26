# Wynncraft All in One: what is known

Unofficial. Since 0.4.0 the map, waypoints and party menu, since 0.5.0 the inventory and since 0.6.0 the tooltip features, are ported from Wynntils (LGPL-3.0, commit `97106f9`), and since 0.8.0 raids and bank from WynnExtras (GPL-3.0, commit `c8c9dd2`), with Wynntils'
map data (Static-Storage, MIT); bars, item rolls and spell keys were written without it. Notices are in
`assets/wynncraft_all_in_one/notice.txt`. Built for Horizon `0342a42`.

| Behaviour | Evidence | State |
|---|---|---|
| Health, mana, level in the action bar | captured in game, matched to a screenshot | coded, tested on capture |
| Health is left of centre, mana right; the server sends them in either order | swapped bars seen on Wynncraft in 0.2.0, matching in 0.2.1 | coded; the second order is tested on a rearranged capture |
| Effect timers from the tab list footer, `Name (m:ss)` | none yet | assumed |
| Spell combos RLR, RRR, RLL, RRL; swapped for Archer | general game knowledge; click counts tested in a local world | not confirmed on Wynncraft |
| Weapon detected by the lore line `Class Type` | captured spear | coded, tested |
| One spell per press, never queued or looped | wynncraft.com/rules, rule 2 | coded, tested |
| Default keys Z X V R (C is Zoomify's, B Horizon's emote wheel) | tested in game | differs from the original |
| Spell keys can be any key or mouse button; with a weapon held, a key the game also uses only casts | casts tested in a local world with Shift, middle, left and F6; blocking the game's action follows Horizon's documented `key_mapping_pre` | blocking not yet seen in game: the control socket skips that hook |
| Roll % = (value - worst) / (best - worst), ranges from the public item API | 7 captured rolled items, 5 of them in tests; 2 seen on Wynncraft | coded, tested |
| Dial glyph U+E000 to U+E023 is the roll, no hand is the worst | 16 captured dials | coded; used alone (`~`) when the item is unknown or its range no longer fits |
| Overall % is the plain average of the rolls | Wynntils source | coded, tested |
| Spell names in `... Cost` lines | Bash and Uppercut captured, the rest general game knowledge | assumed for the rest; a wrong name falls back to the dial |
| Map, minimap, icons, zoom, toolbar, editor, manager, territories, gathering filter | Wynntils source; used in a local world, map and minimap seen on Wynncraft | coded, tested |
| Party list, "not in a party" | Wynntils' chat patterns; the second seen on Wynncraft | the messages for joining, leaving and inviting are not yet seen live |
| Tracked quest: sidebar "Tracked ...:", name in white, place as `[x, y, z]` | Wynntils source; sidebar packets and line format seen on Wynncraft with a daily objective | no tracked quest seen live yet; a step without coordinates gets no marker |
| Waypoints for opened loot chests | Wynntils source | not yet seen live |
| Tool tier, mount potential, scroll place, potion uses, emerald count | captured items; seen on Wynncraft | coded, tested |
| Powders, keys, amplifiers, unidentified items, durability | Wynntils' name patterns, sample items in a local world | not yet seen live |
| Lock, favourite, drop blocking, loot chest guard, search box | tested in a local world with chests named like Wynncraft's | menu titles and page buttons are Wynntils' patterns, not yet seen live |
| Search turns one page per Enter; Wynntils pages on by itself | wynncraft.com/rules, rule 2 | differs from the original |
| Locks belong to slots, not to a character | | differs from the original |
| Rarity highlights | Wynncraft's own resource pack draws them | left out |
| Hidden rolls: 30 to 130 % of the base value, 70 to 130 % for bad stats | Wynntils source; gives 18194 of the item API's 18195 ranges | coded, tested; chances seen on Wynncraft |
| Stat orders and groups | Wynntils' StatListOrderer; every stat in the item table is in all three | coded, tested; groups seen on Wynncraft |
| Roll colours, decimals, average of dials (`~`) for crafted and unknown gear | Wynntils' ItemStatInfoFeature | coded, tested; crafted gear not yet seen |
| Rainbow for the best hidden roll: the dial is coloured `#00f000` | Wynntils' WynncraftShaderColor | coded, tested with a made-up line; not yet seen live |
| Weights of each stat | api.wynnpool.com | Nori's weights left out: Wynntils gets them from its own server |
| Activity icons: a floating text whose first signs are U+CFFF8, U+E010 to U+E014, U+CFFDE and the activity's glyph | Wynntils' ActivityBeaconMarkerKind | coded, tested; seen live |
| Activity beams: a potion on display in the beam's colour | Wynntils' ActivityBeaconKind | the tracked activity's is hidden, others and lootruns' stay; tested in a local world with made-up displays, not yet seen live |
| The tracked activity is where the server points the compass | Wynntils' ActivityModel | coded, tested; not yet seen live |
| The tracked activity's text, top right | Wynntils' ContentTrackerOverlay and ActivityTrackerScoreboardPart | the sidebar without it is drawn anew, without its title |
| Daily and weekly guild objectives, bottom left | Wynntils' DailyObjectiveOverlay, GuildObjectiveOverlay and their scoreboard parts | Wynntils has them at the bottom right |
| Quests you can start | read from the content book pages you open, forgotten when you leave the world | coded, tested |
| Item pictures | item API's icon and custom model numbers, drawn from Wynncraft's resource pack | 103 player-head items have none |
| Spells cast by hand | the action bar's `… Cast!`, as Wynntils' SpellCastSegmentMatcher | the text was seen live |
| Weapon and body moves | written anew; nothing taken from WynnAnimated | all moves seen in a local world |
| Comparing with worn items | seen on Wynncraft with two rings | boxes are plain, not Wynncraft's own frames |
| Unidentified items: `Unidentified <kind>`, `a-b Level Range` | Wynntils' patterns, sample item in a local world | not yet seen live; items the API marks as never dropped are left out, Wynntils uses its own source list |
| Ingredient pouch lines `n x Name` | Wynntils' pattern, sample item in a local world | only an empty pouch seen live |
| Item weights | come from other sites over the network | left out |
| Class bars, tower bar, bomb bars | Wynntils' boss bar patterns, made-up bars in a local world | not yet seen live |
| Totem and kill labels, from entity data packets | Wynntils' label patterns, made-up labels in a local world | not yet seen live |
| World name in the tab list, `Global [EU22]` | seen on Wynncraft | coded, tested |
| Bomb bells, notices, mentions, clickable places | Wynntils' chat patterns, made-up lines in a local world | not yet seen live |
| Red edge at low health, healing potions held back, trade market prices, death place, silence key | Wynntils source; prices have unit tests | not yet tried in game |
| Screens over the seaskipper, guild log, trade market and content book menus; circles of the Farsighted and Myopic gambits | after Wynntils' screens; one press or wheel notch is one click, and there is no paging by itself, so search covers the pages the player has turned to; the trade market is read in its old and current layout (nine columns of listings, buttons in the bottom row, `Price` over `2 x 577²`); a right click in the book opens the wiki | seaskipper, trade market and content book used on Wynncraft on 2026-12-25, without buying or tracking; guild log only with a made-up menu (the character had no guild); circles only unit-tested |
| Left out: lootrun beacon counts, arrow shield, guardian angel and mantle trackers, trade market bulk sell and price match, range circles of others | the trackers go by the resource pack's model tables, which a mod can't read; selling and pricing click and type for the player | missing |
| Summons, shaman mask, damage nearby, lootrun missions, rerolls and results | Wynntils' patterns (its own test lines for labels); made-up labels, subtitle, title and chat in a local world | coded, tested; not yet seen live. The damage counts everyone's nearby, as the original does. Beacon counts are missing |
| Chat tabs | Wynntils' patterns; made-up lines in a local world | seen: lines go and come back. The mod shows its own copy of each line, as Horizon lets a mod take away only its own; the last 100 are kept. The marks of Wynncraft's channels are not yet seen live |
| Nicknames, Wynnic and Gavellian | Wynntils source; made-up lines in a local world | reading seen, writing `[[...]]` and `<<...>>` only unit-tested. No transcriber is asked for |
| Reach of major IDs, token collectors, New Sun bar | Wynntils source; made-up gear, labels and boss bar in a local world | not yet seen live. Circles only for you: Wynncraft doesn't send what others wear |
| Chests between mythics, durability and pouch bars, hidden armour, command keys, trade market search | Wynntils source; tried in a local world | not yet seen live. The search types the name into the chat box; you press Search and Enter |
| Blue edge when casting | Wynntils source, from the mana the action bar shows | only unit-tested |
| The player's own name | read in a local world | was never found before 0.14.0, so own totems, mentions and summons were missed |
| No trades or duels while fighting | Wynntils source | not yet tried in game; off by default, since it drops the whole click |
| Wars in 7 days, chains in raids, time before messages | WynnExtras source; war count and time seen in a local world | chains only written, not tried; the clock is UTC plus the hours you set |
| Not possible for a sandboxed mod | no network, no clipboard | far away players and territory owners are missing; export and import use files |

Map tables and pictures come from `tools/make_map.py`.

Item data is in `src/table_items.rs` and `src/table_ingredients.rs`. After a Wynncraft update: `python3 tools/make_items.py`, then rebuild.
| Raid rooms, times, best run, history, session; large alerts | WynnExtras source; one made-up raid played in a local world | coded, tested; no real raid seen yet |
| Bank pages remembered when opened, searchable in the Bank tab | WynnExtras source; a made-up bank chest in a local world | titles and page buttons not yet seen live; it never turns pages by itself |
| Character bank kept apart by the id in the compass lore | WynnExtras source | not yet seen live |
| War start and curse timers, ending effects, low durability | WynnExtras source, unit tests | not yet seen live |
| `/chat a`, `/chat p`, `/chat g` | switching tested in a local world | sending to party or guild not yet tried on Wynncraft |
| WynnExtras: skill point assignment, quick repair, requeue, aspect scanning, starting crafts, skipping dialogue, bank paging | wynncraft.com/rules, rule 2 | left out: they act for the player |
| Crafting preview | WynnExtras source, ingredients and recipes from the public API; a made-up crafting table in a local world | coded, tested; menu layout and material stars not yet seen live. Weapon damage is for normal speed, powders are not known |
| Trade totals | WynnExtras source; a made-up trade in a local world | not yet seen live |
| Profession XP, from chat and labels | WynnExtras source; made-up chat in a local world | not yet seen live |
| Alert words, hidden words | tested in a local world | done |
| Hidden players, guild raid click guard, Blood Sorrow timer | WynnExtras source | coded, not yet tried in game |
| Look up: player, guild, rankings, loot pools | WynnExtras source; live answers seen in a local world | done; one page each, simpler than the original's screens |
| Item weights | WynnExtras source, wynnpool.com | coded, not yet seen on an item; off by default |
| WynnExtras: badges, achievements, aspect uploads, heartbeats | they send player data to wynnextras.com | left out |
| Item guide, shopping list, crafter | WynnExtras source, public API; tried in a local world | done; the shopping list copies a name for the trade market, it doesn't type or click there |
| Build planner | WynnExtras' formulas (`BuildCalculator`), public API; tried in a local world | done for gear; 14 tome slots; no powders, aspects, set bonuses or WynnBuilder links, and one spell per class |
| Ability trees, a player's tree | public API; live answers seen in a local world | done; 50 points, plans are kept per class |
| Mount feeding helper | WynnExtras source; a made-up stable in a local world | not yet seen live; it only shows what to feed |
| Tower pace, aura countdown, marker for the next war | WynnExtras source; made-up boss bar and subtitle in a local world | not yet seen live; the marker was only unit-tested as part of the wars list |
| Tetris | written anew | done |
| Place names, server speed, worn gear, totem warning, war horn, hidden numbers, cutscene crosshair, `emeralds`, `count` | ideas of WynnWanderer, WynnCurrency and Avomod (MIT), WynnExtras and Wynntils; written anew, sounds are the game's | seen in a local world with made-up lines, except the horn and the crosshair, which are not yet seen |
| Shared items, chat bubbles, copying, joined lines, older chat, bomb relay | Wynntils' encoding standard and stat ids (Static-Storage, MIT), idea of WynnBubbles; made-up chat in a local world | done; the bomb keys and the copying click are not yet tried |
| Sell guard, marks, bank page names, pouch keys, copy as text, wheel paging, guild bank key | Wynntils and WynnExtras ideas, written anew; made-up chests in a local world | done; wheel paging and the guild bank key are not yet tried |
| Weather by region | the idea of Dynamic Weather for Wynncraft; written anew with its own regions | darkens the sky in a local world; drops not yet seen, Wynncraft's biomes decide whether they fall |
| Node boxes, own name, paths, territory name | Wynntils; seen in a local world | done |
| Class bars and warnings above the spell clicks | Wynntils' place for the clicks, Wynncraft's own pictures in a local world | done; the height is a setting |
| Territory owners, `lastseen`, `online` | public API, unit tests | not yet seen in game |
| Reward chests since a mythic, lootrun trials, spell message, swapped clicks, jump bar, mount camera | Wynntils source; a made-up raid chest in a local world | the rest is not yet seen in game |
| Ghost players, tripwires, larger mythic boxes, brightness, a join button in the main menu | Horizon gives mods no way to do these yet | left out |
| Command wheel, zoom, clock, speed, purse, reminders, sums, kept items, saved builds | ideas of Wynntils and Avomod, written anew; seen in a local world | done |
| To-do list, nearest service, place in chat, message search, session summary, low mana warning | own ideas; the map data is Wynntils' | seen in a local world, except the mana warning |
| Lootrun beacon counts, warning for a full inventory | Wynntils' beacon colours; unit test for the first | not yet seen in game |
| WynnBuilder links, season leaderboard | the public API has no list of the season | not done |
| Repeated messages | WynnExtras stacks them with a count | only hiding them is possible: Horizon can't change a line already in chat. Off by default |
| WynnExtras: class selection and encounter screens | they redraw a menu and click in it | left out |
| WynnExtras: media preview | it loads pictures from any site named in chat, which tells that site your address | left out |
| WynnExtras: spell hider | it goes by hashes of the resource pack's model files, which a Horizon mod can't read | left out |
| Voices of Wynn | its index, public sound server; a typed-out dialogue box in a local world, and the game's own sound output compared with the recording | done, on by default; heard from the speaker when their name is found nearby, otherwise at the listener, without its reverb. Since 0.25.0 the box is read from the plain text of the action bar, tried with dialogue recorded on Wynncraft; before that nothing was heard there. Since 0.25.1 only what follows the box's own sign counts, as a key hint can stand ahead of it. Not yet heard on Wynncraft itself since |
| Party members | Wynncraft's public API for places (kept there for 15 seconds), the sidebar for health; pretend members in a local world | done; near members move at once, far ones every 15 seconds. Wynncraft tells nobody the mana of others, so only players of this mod see each other's, through the server in `server/`; Wynntils' own server for it is not used. Not yet seen with a real party |
| Wynnventory: prices | its server only answers with the key built into that mod, which is not ours to use | instead the lowest price you last saw in the trade market is remembered on your computer; a made-up market in a local world |
| Wynnventory: loot pools | public API | done with `/lootpools` |
| Dialogue Skip | it presses the key for you | left out: Wynncraft's rule on automation |
| Continue after the voice | Voices of Wynn's auto progress, off by default there and here | done: one press of sneak for a line whose recording has ended, only while the box says `to continue`. Wynncraft's rule on macros does not name it as allowed; not yet tried on Wynncraft |
| WynnVista | its place outlines (MIT); all four seen in a local world | drawn anew with plain see-through faces; not yet seen on Wynncraft |
| WynnHandScale, WynnAnimated | only their public descriptions; written anew, seen in a local world | done with other looks, for your own attacks and spells |
| WynnMounts | | the mount feeding helper does this part |
| WynnLODGrabber | it fetches data for Voxy and Distant Horizons, which Horizon doesn't have | left out |
| WynnIris | a change to Iris; Horizon has its own shaders | left out |
| Weather Changer, ItemPhysic Lite | written anew, evening and flat items seen in a local world | done; it only changes what you see. Rain and storm are not yet seen |
| Other mods of the pack without a Horizon version | `horizon-launcher mods check` | left out |
