//! Wynncraft rules in plain Rust, with no game types, so they are tested without the game.

/// Digits of the health and mana numbers sit at U+E010..=U+E019, their slash at U+E01F.
const STAT_DIGIT: u32 = 0xE010;
const STAT_SLASH: u32 = 0xE01F;
/// The combat level's digits sit at U+E000..=U+E009, straight after the U+E134 badge.
const LEVEL_DIGIT: u32 = 0xE000;
const LEVEL_BADGE: u32 = 0xE134;
/// The pen move of -1 between two digits of one number.
const DIGIT_JOIN: u32 = 0xCFFFF;
const PEN_ZERO: i32 = 0xD0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stat {
    pub now: u32,
    pub max: u32,
}

impl Stat {
    pub fn fraction(self) -> f32 {
        if self.max == 0 { 0.0 } else { (self.now as f32 / self.max as f32).clamp(0.0, 1.0) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActionBar {
    pub mana: Option<Stat>,
    pub health: Option<Stat>,
    pub level: Option<u32>,
}

fn digit(code: u32, base: u32) -> Option<u32> {
    code.checked_sub(base).filter(|d| *d < 10)
}

pub fn parse_action_bar(text: &str) -> ActionBar {
    let tokens = tokens(text);
    let mut bar = ActionBar::default();
    let mut clash = false;
    let mut i = 0;
    while i < tokens.len() {
        let Some((now, after)) = number(&tokens, i, STAT_DIGIT) else {
            i += 1;
            continue;
        };
        let start = i;
        i = after;
        let slash = skip_move(&tokens, after);
        if tokens.get(slash) == Some(&Token::Glyph(STAT_SLASH))
            && let Some((max, end)) = number(&tokens, skip_move(&tokens, slash + 1), STAT_DIGIT)
        {
            // The server sends the two in either order, but each starts from the screen's
            // centre: health is drawn to its left, mana to its right.
            let side = match start.checked_sub(1).map(|before| tokens[before]) {
                Some(Token::Move(by)) if by < 0 => &mut bar.health,
                Some(Token::Move(_)) => &mut bar.mana,
                _ => return ActionBar::default(),
            };
            clash |= side.replace(Stat { now, max }).is_some();
            i = end;
        }
    }
    // A layout this version doesn't know: showing nothing beats showing wrong bars.
    if clash || bar.health.is_none() || bar.mana.is_none() {
        bar = ActionBar::default();
    }
    // The level's digits are kerned apart, so its number ignores pen moves.
    let solid: Vec<Token> =
        tokens.into_iter().filter(|t| matches!(t, Token::Glyph(_))).collect();
    bar.level = solid
        .iter()
        .position(|t| *t == Token::Glyph(LEVEL_BADGE))
        .and_then(|at| number(&solid, at + 1, LEVEL_DIGIT))
        .map(|(level, _)| level);
    bar
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Glyph(u32),
    /// The pen moves by this many pixels. The -1 that joins a number's digits is left out.
    Move(i32),
}

fn tokens(text: &str) -> Vec<Token> {
    text.chars()
        .map(u32::from)
        .filter_map(|code| match code {
            0xE000..=0xF8FF => Some(Token::Glyph(code)),
            DIGIT_JOIN => None,
            0xCF000..=0xD1000 => Some(Token::Move(code as i32 - PEN_ZERO)),
            _ => None,
        })
        .collect()
}

fn skip_move(tokens: &[Token], at: usize) -> usize {
    at + usize::from(matches!(tokens.get(at), Some(Token::Move(_))))
}

fn number(tokens: &[Token], start: usize, base: u32) -> Option<(u32, usize)> {
    let mut value: Option<u32> = None;
    let mut at = start;
    while let Some(Token::Glyph(code)) = tokens.get(at)
        && let Some(d) = digit(*code, base)
    {
        value = Some(value.unwrap_or(0).checked_mul(10)?.checked_add(d)?);
        at += 1;
    }
    value.map(|v| (v, at))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub name: String,
    pub seconds: u32,
}

/// Timed lines such as `Name (1:30)`, read from the tab list's footer.
pub fn parse_effects(footer: &str) -> Vec<Effect> {
    footer.lines().flat_map(effects_in_line).take(20).collect()
}

fn effects_in_line(line: &str) -> Vec<Effect> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        let Some(len) = rest[open..].find(')') else { break };
        if let Some(seconds) = clock(&rest[open + 1..open + len]) {
            let name: String =
                rest[..open].chars().filter(|c| c.is_ascii_graphic() || *c == ' ').collect();
            let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            if !name.is_empty() {
                found.push(Effect { name, seconds });
            }
        }
        rest = &rest[open + len + 1..];
    }
    found
}

fn clock(text: &str) -> Option<u32> {
    let (minutes, seconds) = text.trim().split_once(':')?;
    let (minutes, seconds) = (minutes.parse::<u32>().ok()?, seconds.parse::<u32>().ok()?);
    (seconds < 60).then(|| minutes.checked_mul(60)?.checked_add(seconds)).flatten()
}

pub fn is_wynncraft(address: &str) -> bool {
    let host = address.split(':').next().unwrap_or("").trim_end_matches('.').to_ascii_lowercase();
    host == "wynncraft.com" || host.ends_with(".wynncraft.com")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Archer,
    Other,
}

/// What the held item's lore says, or None when it is not a class weapon.
pub fn weapon(lore: &[String]) -> Option<Weapon> {
    let line = lore.iter().find(|line| line.contains("Class Type"))?;
    Some(if line.contains("Archer") { Weapon::Archer } else { Weapon::Other })
}

/// The three clicks of spell 0..=3. Archers click every spell with the buttons swapped.
pub fn combo(spell: usize, weapon: Weapon) -> [Click; 3] {
    use Click::{Left as L, Right as R};
    let clicks = [[R, L, R], [R, R, R], [R, L, L], [R, R, L]][spell.min(3)];
    match weapon {
        Weapon::Other => clicks,
        Weapon::Archer => clicks.map(|c| if c == L { R } else { L }),
    }
}

/// One spell at a time: Wynncraft's rule 2 allows a macro to enter a single 3-click spell, so
/// a press during a cast is dropped, never queued.
#[derive(Debug, Default)]
pub struct Caster {
    cast: Option<Cast>,
}

#[derive(Debug)]
struct Cast {
    clicks: [Click; 3],
    weapon: Weapon,
    next: usize,
    wait: u32,
}

impl Caster {
    pub fn start(&mut self, spell: usize, weapon: Weapon) -> bool {
        if self.cast.is_some() {
            return false;
        }
        self.cast = Some(Cast { clicks: combo(spell, weapon), weapon, next: 0, wait: 0 });
        true
    }

    pub fn weapon(&self) -> Option<Weapon> {
        self.cast.as_ref().map(|cast| cast.weapon)
    }

    pub fn abort(&mut self) {
        self.cast = None;
    }

    /// Advances one tick: the click to make now, if any. Clicks are `interval` ticks apart.
    pub fn tick(&mut self, interval: u32) -> Option<Click> {
        let cast = self.cast.as_mut()?;
        if cast.wait > 0 {
            cast.wait -= 1;
            return None;
        }
        let Some(click) = cast.clicks.get(cast.next).copied() else {
            self.cast = None;
            return None;
        };
        cast.next += 1;
        cast.wait = interval.max(1) - 1;
        Some(click)
    }
}

/// Whether pressing `input` with `held` modifiers presses a binding, by Horizon's own rule:
/// extra held modifiers don't matter.
pub fn pressed_by(input: &str, held: u32, key: &str, modifiers: u32) -> bool {
    input == key && modifiers & held == modifiers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_captured_action_bar() {
        let bar = parse_action_bar(include_str!("../tests/data/actionbar_1.txt"));
        assert_eq!(bar.mana, Some(Stat { now: 165, max: 165 }));
        assert_eq!(bar.health, Some(Stat { now: 7385, max: 7385 }));
        assert_eq!(bar.level, Some(76));
    }

    #[test]
    fn either_order_reads_the_same() {
        let text = include_str!("../tests/data/actionbar_1.txt");
        let chars: Vec<char> = text.chars().collect();
        let at = |code: u32| chars.iter().position(|c| *c as u32 == code).unwrap();
        // Mana runs from its +45 to its -84, health from its -89 (the one after) to its +38.
        let (mana, health) = (at(0xD0000 + 45), at(0xD0000 - 84) + 1);
        let end = at(0xD0000 + 38) + 1;
        let swapped: String = chars[..mana]
            .iter()
            .chain(&chars[health..end])
            .chain(&chars[mana..health])
            .chain(&chars[end..])
            .collect();
        assert_ne!(swapped, text);
        assert_eq!(parse_action_bar(&swapped), parse_action_bar(text));
    }

    #[test]
    fn unknown_layouts_show_nothing() {
        assert_eq!(parse_action_bar(""), ActionBar::default());
        assert_eq!(parse_action_bar("\u{e011}\u{e01f}\u{e012}").health, None);
        assert_eq!(parse_action_bar("\u{e011}\u{e01f}").mana, None);
        let huge = format!("{}\u{e01f}\u{e011}", "\u{e019}".repeat(40));
        assert_eq!(parse_action_bar(&huge), ActionBar::default());
    }

    #[test]
    fn effects_need_a_name_and_a_clock() {
        let read = parse_effects("Status Effects\n\u{e000} Speed Boost (1:05)  War Scream (0:09)\nx (soon)\n(0:10)");
        assert_eq!(
            read,
            [
                Effect { name: "Speed Boost".into(), seconds: 65 },
                Effect { name: "War Scream".into(), seconds: 9 }
            ]
        );
        assert!(parse_effects("bad (1:75) open (1:0").is_empty());
    }

    #[test]
    fn only_wynncraft_hosts() {
        assert!(is_wynncraft("play.wynncraft.com:25565"));
        assert!(is_wynncraft("PLAY.WYNNCRAFT.COM."));
        assert!(!is_wynncraft("notwynncraft.com"));
        assert!(!is_wynncraft("wynncraft.com.example.org"));
    }

    #[test]
    fn weapon_from_lore() {
        let lore = |s: &str| vec!["Slow".to_owned(), s.to_owned()];
        assert_eq!(weapon(&lore("Class Type Warrior/Knight")), Some(Weapon::Other));
        assert_eq!(weapon(&lore("Class Type Archer/Hunter")), Some(Weapon::Archer));
        assert_eq!(weapon(&lore("Potion of Healing")), None);
    }

    #[test]
    fn one_press_is_exactly_three_spaced_clicks() {
        use Click::{Left as L, Right as R};
        let mut caster = Caster::default();
        assert!(caster.start(0, Weapon::Other));
        let mut seen = Vec::new();
        for _ in 0..20 {
            seen.push(caster.tick(2));
            assert!(seen.len() > 6 || !caster.start(1, Weapon::Other), "a cast must not queue");
        }
        assert_eq!(seen[..6], [Some(R), None, Some(L), None, Some(R), None]);
        assert!(seen[6..].iter().all(Option::is_none));
        assert_eq!(combo(3, Weapon::Archer), [L, L, R]);
    }

    #[test]
    fn a_chord_only_takes_the_key_while_its_modifiers_are_held() {
        const SHIFT: u32 = 1;
        const CONTROL: u32 = 2;
        assert!(pressed_by("key.mouse.left", 0, "key.mouse.left", 0));
        assert!(pressed_by("key.keyboard.1", CONTROL, "key.keyboard.1", 0));
        assert!(pressed_by("key.keyboard.1", SHIFT | CONTROL, "key.keyboard.1", SHIFT));
        assert!(!pressed_by("key.keyboard.1", 0, "key.keyboard.1", SHIFT));
        assert!(!pressed_by("key.keyboard.1", 0, "key.keyboard.2", 0));
    }
}
