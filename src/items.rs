//! Stat rolls: how good each identification of a Wynncraft item is, from its tooltip lines.
use std::sync::OnceLock;

/// `name<TAB>label:r|p:worst:best,...`, sorted by name; made by tools/make_items.py.
static TABLE: &str = include_str!("items.tsv");

/// The roll dial: this glyph is its frame, and the next one its hand, U+E000 (lowest above
/// zero) to U+E023 (best). A dial with no hand is the worst roll.
const DIAL: u32 = 0xE023;
const DIAL_FIRST: u32 = 0xE000;
const DIAL_STEPS: f32 = 36.0;
/// How far the dial may be from the exact roll; captured dials were at most 9 points off.
const DIAL_SLACK: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll {
    /// The tooltip line it is on.
    pub line: usize,
    /// 0.0 is the worst roll, 1.0 the best.
    pub quality: f32,
    /// The value's worst and best, or None when only the dial is known.
    pub range: Option<(i32, i32)>,
}

#[derive(Debug, PartialEq)]
struct Shown {
    line: usize,
    label: String,
    percent: bool,
    value: i32,
    dial: f32,
}

#[derive(Clone, Copy)]
struct Range<'a> {
    label: &'a str,
    raw: bool,
    worst: i32,
    best: i32,
}

pub fn clean(text: &str) -> String {
    let ascii: String = text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').collect();
    ascii.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn rolls(name: &str, lines: &[String]) -> Vec<Roll> {
    let shown: Vec<Shown> =
        lines.iter().enumerate().filter_map(|(line, text)| shown(line, text)).collect();
    if shown.is_empty() {
        return Vec::new();
    }
    // One name can be several items (a Masterwork and its original): the one that explains the
    // most lines is the one held.
    let known = entries(&clean(name))
        .map(|stats| {
            let ranges = parse_ranges(stats);
            shown.iter().map(|s| exact(s, &ranges)).collect::<Vec<_>>()
        })
        .max_by_key(|fits| fits.iter().flatten().count())
        .unwrap_or_else(|| vec![None; shown.len()]);
    shown
        .iter()
        .zip(known)
        .map(|(s, fit)| match fit {
            Some((quality, range)) => Roll { line: s.line, quality, range: Some(range) },
            None => Roll { line: s.line, quality: s.dial, range: None },
        })
        .collect()
}

/// The item's average roll, only when every roll is exact.
pub fn overall(rolls: &[Roll]) -> Option<f32> {
    let exact = !rolls.is_empty() && rolls.iter().all(|r| r.range.is_some());
    exact.then(|| rolls.iter().map(|r| r.quality).sum::<f32>() / rolls.len() as f32)
}

fn exact(shown: &Shown, ranges: &[Range<'_>]) -> Option<(f32, (i32, i32))> {
    let same = || ranges.iter().filter(|r| r.label == shown.label);
    // `+15` and `+15%` are different stats where an item can have both.
    let range = same().find(|r| r.raw != shown.percent).or_else(|| same().next())?;
    let quality = (shown.value - range.worst) as f32 / (range.best - range.worst) as f32;
    // The server's dial is the check on this table: a value outside its range, or a dial that
    // disagrees, means the item changed since the table was made.
    ((0.0..=1.0).contains(&quality) && (quality - shown.dial).abs() <= DIAL_SLACK)
        .then_some((quality, (range.worst, range.best)))
}

fn shown(line: usize, text: &str) -> Option<Shown> {
    let chars: Vec<char> = text.chars().collect();
    let sign = (0..chars.len().checked_sub(1)?)
        .find(|&i| matches!(chars[i], '+' | '-') && chars[i + 1].is_ascii_digit())?;
    let label = label(&clean(&chars[..sign].iter().collect::<String>()))?;
    let digits: String = chars[sign + 1..]
        .iter()
        .take_while(|c| c.is_ascii_digit() || **c == ',')
        .filter(|c| **c != ',')
        .collect();
    let size: i32 = digits.parse().ok()?;
    let rest = &chars[sign + 1..];
    let glyphs: Vec<u32> =
        rest.iter().map(|c| *c as u32).filter(|c| (0xE000..=0xF8FF).contains(c)).collect();
    let dial = match glyphs[..] {
        [DIAL] => 0.0,
        [DIAL, hand] if (DIAL_FIRST..=DIAL).contains(&hand) => {
            (hand - DIAL_FIRST + 1) as f32 / DIAL_STEPS
        }
        _ => return None,
    };
    Some(Shown {
        line,
        label,
        percent: rest.iter().find(|c| !c.is_ascii_digit() && **c != ',') == Some(&'%'),
        value: if chars[sign] == '-' { -size } else { size },
        dial,
    })
}

/// A displayed stat name as the table spells it.
fn label(name: &str) -> Option<String> {
    if let Some(spell) = name.strip_suffix(" Cost")
        && let Some(number) = spell_number(spell)
    {
        return Some(format!("spellcost{number}"));
    }
    let label: String =
        name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
    (!label.is_empty()).then_some(label)
}

fn spell_number(spell: &str) -> Option<usize> {
    const SPELLS: [[&str; 5]; 4] = [
        ["Bash", "Heal", "Arrow Storm", "Spin Attack", "Totem"],
        ["Charge", "Teleport", "Escape", "Dash", "Haul"],
        ["Uppercut", "Meteor", "Arrow Bomb", "Multihit", "Aura"],
        ["War Scream", "Ice Snake", "Arrow Shield", "Smoke Bomb", "Uproot"],
    ];
    SPELLS.iter().position(|names| names.contains(&spell)).map(|i| i + 1)
}

fn entries(name: &str) -> impl Iterator<Item = &'static str> {
    static LINES: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    let lines = LINES.get_or_init(|| TABLE.lines().filter_map(|l| l.split_once('\t')).collect());
    let start = lines.partition_point(|(n, _)| *n < name);
    let end = start + lines[start..].partition_point(|(n, _)| *n == name);
    lines[start..end].iter().map(|(_, stats)| *stats)
}

fn parse_ranges(stats: &str) -> Vec<Range<'_>> {
    stats
        .split(',')
        .filter_map(|stat| {
            let mut parts = stat.split(':');
            let (label, raw) = (parts.next()?, parts.next()? == "r");
            let (worst, best) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            (worst != best).then_some(Range { label, raw, worst, best })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn captured(name: &str) -> (String, Vec<String>) {
        let mut items = include_str!("../tests/data/tooltips.txt").split('@').skip(1);
        let item = items.find(|item| clean(item.lines().next().unwrap()) == name).unwrap();
        let mut lines = item.lines().map(str::to_owned);
        (lines.next().unwrap(), lines.collect())
    }

    fn percents(name: &str) -> Vec<(Option<(i32, i32)>, i32)> {
        let (name, lines) = captured(name);
        rolls(&name, &lines).iter().map(|r| (r.range, (r.quality * 100.0).round() as i32)).collect()
    }

    #[test]
    fn captured_items_roll_exactly() {
        assert_eq!(
            percents("Dragon's Eye Bracelet"),
            [
                (Some((3, 13)), 40),
                (Some((2, 7)), 80),
                (Some((3, 12)), 33),
                (Some((-10, -6)), 0),
                (Some((-1, -3)), 50)
            ]
        );
        assert_eq!(
            percents("Draoi Fair"),
            [(Some((3, 13)), 100), (Some((15, 64)), 0), (Some((-1, -3)), 50)]
        );
        assert_eq!(percents("Detective's Ring"), [(Some((3, 13)), 90), (Some((2, 9)), 14)]);
        assert_eq!(percents("Champion Boots"), [(Some((6, 26)), 55)]);
    }

    #[test]
    fn fixed_items_have_no_rolls() {
        assert!(percents("Bob's Mythic Spear").is_empty());
        assert!(percents("Royal Stormy Amulet").is_empty());
    }

    #[test]
    fn overall_is_the_average_of_exact_rolls() {
        let (name, lines) = captured("Champion Chestplate");
        assert!((overall(&rolls(&name, &lines)).unwrap() - 0.95).abs() < 0.001);
        assert_eq!(overall(&[]), None);
    }

    #[test]
    fn an_unknown_or_changed_item_falls_back_to_the_dial() {
        let (_, lines) = captured("Champion Boots");
        let unknown = rolls("No Such Item", &lines);
        assert_eq!(unknown[0].range, None);
        assert!((unknown[0].quality - 19.0 / 36.0).abs() < 0.001);
        assert_eq!(overall(&unknown), None);
        let changed = vec!["Combat Experience +90% \u{e023}\u{e012}".to_owned()];
        assert_eq!(rolls("Champion Boots", &changed)[0].range, None);
    }

    #[test]
    fn the_table_is_sorted_and_whole() {
        let names: Vec<&str> = TABLE.lines().map(|l| l.split_once('\t').unwrap().0).collect();
        assert!(names.len() > 3000 && names.is_sorted());
        for line in TABLE.lines() {
            let stats = line.split_once('\t').unwrap().1;
            assert_eq!(parse_ranges(stats).len(), stats.split(',').count(), "{line}");
        }
    }
}
