//! The floating icons Wynncraft puts where a tracked activity is. The server points the compass at
//! the same place, so the mod can show its own marker there and leave the icon out, as Wynntils does.
use crate::quest::Body;
use crate::waypoints::Marker;
use crate::world;
use std::collections::HashMap;

#[derive(Default)]
pub struct Signs {
    shown: HashMap<i32, &'static (char, &'static str, &'static str)>,
    compass: Option<[i32; 3]>,
}

/// The icon's glyph (Wynntils' ActivityBeaconMarkerKind), what it stands for, and our icon.
static KINDS: [(char, &str, &str); 12] = [
    ('\u{E001}', "Boss altar", "boss_altar"),
    ('\u{E002}', "Discovery", "waypoint"),
    ('\u{E003}', "Cave", "cave"),
    ('\u{E004}', "Dungeon", "dungeon_entrance"),
    ('\u{E005}', "Lootrun camp", "lootrun_camp"),
    ('\u{E006}', "Mini-quest", "mini_quest_icon"),
    ('\u{E007}', "Quest", "quest_icon"),
    ('\u{E008}', "Raid", "raid_entrance"),
    ('\u{E009}', "Quest", "quest_icon"),
    ('\u{E00A}', "World event", "star"),
    ('\u{E00B}', "Mount enclosure", "mount_enclosure"),
    ('\u{E00C}', "Time trial", "time_trial_icon"),
];

fn kind(label: &str) -> Option<&'static (char, &'static str, &'static str)> {
    let mut chars = label.chars().filter(|c| !c.is_whitespace());
    let frame = [chars.next()?, chars.next()?, chars.next()?];
    let framed = frame[0] == '\u{CFFF8}' && ('\u{E010}'..='\u{E014}').contains(&frame[1]) && frame[2] == '\u{CFFDE}';
    let icon = chars.next().filter(|_| framed)?;
    KINDS.iter().find(|(glyph, ..)| *glyph == icon)
}

impl Signs {
    pub fn label(&mut self, entity: i32, text: &str) {
        match kind(text) {
            Some(kind) => drop(self.shown.insert(entity, kind)),
            None => drop(self.shown.remove(&entity)),
        }
    }

    pub fn hear(&mut self, packet: &str, body: &[u8]) {
        let mut body = Body(body);
        match packet {
            "minecraft:remove_entities" if !self.shown.is_empty() => {
                for _ in 0..body.varint().unwrap_or(0) {
                    let Some(entity) = body.varint() else { return };
                    self.shown.remove(&entity);
                }
            }
            "minecraft:set_default_spawn_position" => self.compass = pointed(body).or(self.compass),
            _ => {}
        }
    }

    pub fn hides(&self, entity: u32) -> bool {
        self.shown.contains_key(&(entity as i32))
    }

    /// Where the tracked activity is, under `name` if that is known.
    pub fn marker(&self, name: Option<&str>) -> Option<Marker> {
        let (_, kind, icon) = self.shown.values().next()?;
        Some(Marker { at: self.compass?, name: name.unwrap_or(kind).to_owned(), icon: world::icon(icon), colour: 0xFF_FFFF })
    }
}

/// A dimension's name, then a place packed as 26 bits of x, 26 of z and 12 of y.
fn pointed(mut body: Body<'_>) -> Option<[i32; 3]> {
    body.string()?;
    let packed = i64::from_be_bytes(body.0.get(..8)?.try_into().ok()?);
    Some([(packed >> 38) as i32, (packed << 52 >> 52) as i32, (packed << 26 >> 38) as i32])
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUEST: &str = "\u{CFFF8}\u{E011}\u{CFFDE}\u{E007}\n38m \u{E000}";

    #[test]
    fn an_activitys_icon_is_known_until_it_goes() {
        let mut signs = Signs::default();
        signs.label(300, QUEST);
        signs.label(301, "Aledar\nNPC");
        assert!(signs.hides(300) && !signs.hides(301));
        assert_eq!(signs.marker(None), None, "no place yet");

        let packed = (-805_i64 & 0x3FF_FFFF) << 38 | (-1590_i64 & 0x3FF_FFFF) << 12 | 67;
        let name = "minecraft:overworld";
        let body = [&[name.len() as u8], name.as_bytes(), &packed.to_be_bytes(), &[0; 8]].concat();
        signs.hear("minecraft:set_default_spawn_position", &body);
        let marker = signs.marker(Some("King's Recruit")).unwrap();
        assert_eq!((marker.at, marker.name.as_str()), ([-805, 67, -1590], "King's Recruit"));

        signs.hear("minecraft:remove_entities", &[1, 0xAC, 0x02]);
        assert!(!signs.hides(300) && signs.marker(None).is_none());
    }

    #[test]
    fn every_icon_is_a_real_one() {
        assert!(KINDS.iter().all(|(_, _, icon)| include!("table_icons.rs").lines().any(|line| line.split('\t').next() == Some(icon))));
    }
}
