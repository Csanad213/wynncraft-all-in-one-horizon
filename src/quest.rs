//! The quest Wynncraft tracks, read from the sidebar the server sends, as Wynntils does.
use crate::waypoints::Marker;
use crate::world;
use std::collections::HashMap;

const SIDEBAR: i32 = 1;

/// The server's objectives by name, each with its lines and their scores. A line's text is the
/// name its score is kept under.
#[derive(Default)]
pub struct Board {
    objectives: HashMap<String, HashMap<String, i32>>,
    shown: String,
    pub changed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tracked {
    pub name: String,
    /// Where the current step is, when its text says so.
    pub marker: Option<Marker>,
}

pub struct Body<'a>(pub &'a [u8]);

impl Body<'_> {
    pub fn varint(&mut self) -> Option<i32> {
        let mut value = 0_u32;
        for shift in (0..35).step_by(7) {
            let (byte, rest) = self.0.split_first()?;
            self.0 = rest;
            value |= u32::from(byte & 0x7F).checked_shl(shift)?;
            if byte & 0x80 == 0 {
                return Some(value as i32);
            }
        }
        None
    }
    pub fn string(&mut self) -> Option<String> {
        let length = usize::try_from(self.varint()?).ok()?;
        let (text, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        String::from_utf8(text.to_vec()).ok()
    }
    fn byte(&mut self) -> Option<u8> {
        let (byte, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(*byte)
    }
}

impl Board {
    pub fn wants(packet: &str) -> bool {
        matches!(
            packet,
            "minecraft:set_score" | "minecraft:reset_score" | "minecraft:set_objective" | "minecraft:set_display_objective"
        )
    }

    pub fn hear(&mut self, packet: &str, body: &[u8]) {
        self.changed |= self.read(packet, Body(body)).is_some();
    }

    fn read(&mut self, packet: &str, mut body: Body<'_>) -> Option<()> {
        match packet {
            "minecraft:set_score" => {
                let (line, objective, score) = (body.string()?, body.string()?, body.varint()?);
                self.objectives.entry(objective).or_default().insert(line, score);
            }
            "minecraft:reset_score" => {
                let line = body.string()?;
                let only = if body.byte()? == 1 { Some(body.string()?) } else { None };
                for (name, lines) in &mut self.objectives {
                    if only.as_ref().is_none_or(|only| only == name) {
                        lines.remove(&line);
                    }
                }
            }
            "minecraft:set_objective" => {
                const REMOVED: u8 = 1;
                let name = body.string()?;
                if body.byte()? == REMOVED {
                    self.objectives.remove(&name);
                }
            }
            "minecraft:set_display_objective" => {
                if body.varint()? == SIDEBAR {
                    self.shown = body.string()?;
                }
            }
            _ => return None,
        }
        Some(())
    }

    /// The sidebar's lines from the top, without colours and padding.
    pub fn lines(&self) -> Vec<String> {
        let Some(shown) = self.objectives.get(&self.shown) else { return Vec::new() };
        let mut lines: Vec<(&String, &i32)> = shown.iter().collect();
        lines.sort_by_key(|(_, score)| std::cmp::Reverse(**score));
        lines.into_iter().map(|(line, _)| plain(line)).collect()
    }

    pub fn tracked(&self) -> Option<Tracked> {
        let mut lines: Vec<(&String, &i32)> = self.objectives.get(&self.shown)?.iter().collect();
        lines.sort_by_key(|(_, score)| std::cmp::Reverse(**score));
        tracked(lines.into_iter().map(|(line, _)| line.as_str()))
    }
}

fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '§' => {
                chars.next();
            }
            // Padding that sets lines apart or moves them.
            'À' | '֎' => {}
            c => out.push(c),
        }
    }
    out.trim().to_owned()
}

/// The lines under "Tracked Quest:" up to an empty one: the name in white, then what to do.
fn tracked<'a>(lines: impl Iterator<Item = &'a str>) -> Option<Tracked> {
    let mut lines = lines.skip_while(|line| !plain(line).contains("Tracked "));
    let header = plain(lines.next()?);
    let (_, kind) = header.split_once("Tracked ")?;
    let kind = kind.strip_suffix(':')?;
    let mut name: Vec<String> = Vec::new();
    let mut task: Vec<String> = Vec::new();
    for line in lines {
        let text = plain(line);
        if text.is_empty() {
            break;
        }
        let part = if task.is_empty() && line.trim_start_matches('À').starts_with("§f") { &mut name } else { &mut task };
        part.push(text);
    }
    let name = name.join(" ");
    let icon = match kind {
        "Quest" => "quest_icon",
        "Mini-Quest" => "mini_quest_icon",
        _ => "waypoint",
    };
    let marker = place(&task.join(" ")).map(|at| Marker { at, name: name.clone(), icon: world::icon(icon), colour: 0xFF_FFFF });
    Some(Tracked { name, marker })
}

/// The first "[x, y, z]" of a text, or "[x, z]".
fn place(task: &str) -> Option<[i32; 3]> {
    task.split('[').skip(1).find_map(|part| {
        let (inside, _) = part.split_once(']')?;
        let numbers: Option<Vec<i32>> =
            inside.split([',', ' ']).filter(|n| !n.is_empty()).map(|n| n.parse().ok()).collect();
        match numbers?[..] {
            [x, y, z] => Some([x, y, z]),
            [x, z] => Some([x, 0, z]),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(text: &str) -> Vec<u8> {
        assert!(text.len() < 128);
        [&[text.len() as u8], text.as_bytes()].concat()
    }
    fn score(board: &mut Board, line: &str, objective: &str, score: u8) {
        board.hear("minecraft:set_score", &[string(line), string(objective), vec![score, 0, 0]].concat());
    }

    #[test]
    fn a_started_quest_is_followed_step_by_step() {
        let mut board = Board::default();
        for (i, line) in ["À", "§b★ §b§lTracked Quest:", "§f King's ", "§fRecruit", "§7Talk to§f Aledar", "§7at §f[-805, 67,", "§f-1590]", "ÀÀ", "§6Objective [1, 2, 3]"]
            .into_iter()
            .enumerate()
        {
            score(&mut board, line, "sb", 12 - i as u8);
        }
        assert_eq!(board.tracked(), None);
        board.hear("minecraft:set_display_objective", &[vec![1], string("sb")].concat());
        let found = board.tracked().unwrap();
        assert_eq!(found.name, "King's Recruit");
        assert_eq!(found.marker.unwrap().at, [-805, 67, -1590]);

        board.hear("minecraft:reset_score", &[string("§7at §f[-805, 67,"), vec![0]].concat());
        board.hear("minecraft:reset_score", &[string("§f-1590]"), vec![1], string("sb")].concat());
        assert_eq!(board.tracked().unwrap().marker, None);
        board.hear("minecraft:set_objective", &[string("sb"), vec![1]].concat());
        assert_eq!(board.tracked(), None);
    }

    #[test]
    fn broken_packets_change_nothing() {
        let mut board = Board::default();
        board.hear("minecraft:set_score", &[200, 1, 65]);
        board.hear("minecraft:set_score", &[0xFF; 9]);
        board.hear("minecraft:set_objective", &[]);
        assert!(!board.changed);
    }

    #[test]
    fn only_bracketed_numbers_are_a_place() {
        assert_eq!(place("Bring [3 Bones] to Tasim at [-752, -1617]"), Some([-752, 0, -1617]));
        assert_eq!(place("Kill 5, 6, 7 zombies"), None);
    }
}
