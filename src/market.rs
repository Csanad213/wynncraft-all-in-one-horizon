//! Remembers what things cost when the player last saw them in the trade market.
//! In the place of Wynnventory's prices, whose server only answers that mod.
use crate::chat;
use crate::items::clean;
use std::collections::BTreeMap;

const DAY: u64 = 86_400;

#[derive(Default)]
pub struct Market {
    /// By name: the lowest price of the last day it was seen, and that day.
    seen: BTreeMap<String, (u64, u64)>,
    pub changed: bool,
}

/// How many are listed and the price of one, from the lines of something in the trade market:
/// `Price` and under it `2 x 16,262² (…)` or `878² (…)`.
pub fn lot(lore: &[String]) -> Option<(u64, u64)> {
    let at = lore.iter().position(|line| matches!(clean(line).trim_end_matches(':'), "Price"))?;
    let line = lore.get(at + 1)?.split_once('²')?.0;
    let line = line.split_once(" - ").map_or(line, |(_, rest)| rest);
    let digits = |text: &str| text.chars().filter(char::is_ascii_digit).collect::<String>().parse::<u64>().ok();
    let (count, one) = line.split_once("x ").map_or((Some(1), line), |(count, one)| (digits(count), one));
    Some((count?, digits(one).filter(|price| *price > 0)?))
}

pub fn listed(lore: &[String]) -> Option<u64> {
    lot(lore).map(|(_, one)| one)
}

pub fn today() -> u64 {
    chat::unix() / DAY
}

/// `1stx 2¼² 5` as Wynncraft's players count: stacks, liquid emeralds, blocks and emeralds.
pub fn counted(price: u64) -> String {
    let parts = [(price / 262_144, "stx"), (price / 4096 % 64, "le"), (price / 64 % 64, "eb"), (price % 64, "e")];
    parts.iter().filter(|(n, _)| *n > 0).map(|(n, unit)| format!("{n}{unit}")).collect::<Vec<_>>().join(" ")
}

impl Market {
    pub fn load(text: &str) -> Self {
        let row = |line: &str| {
            let mut parts = line.split('\t');
            Some((parts.next()?.to_owned(), (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)))
        };
        Self { seen: text.lines().filter_map(row).collect(), changed: false }
    }

    pub fn save(&self) -> String {
        self.seen.iter().map(|(name, (price, day))| format!("{name}\t{price}\t{day}\n")).collect()
    }

    pub fn saw(&mut self, name: &str, price: u64, today: u64) {
        let name = clean(name);
        if name.is_empty() {
            return;
        }
        let new = match self.seen.get(&name) {
            Some((old, day)) if *day == today => (price.min(*old), today),
            _ => (price, today),
        };
        self.changed |= self.seen.insert(name, new) != Some(new);
    }

    pub fn note(&self, name: &str, today: u64) -> Option<String> {
        let (price, day) = self.seen.get(&clean(name))?;
        let when = match today.saturating_sub(*day) {
            0 => "today".to_owned(),
            1 => "yesterday".to_owned(),
            days => format!("{days} days ago"),
        };
        Some(format!("Market: {} ({when})", counted(*price)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lore(price: &str) -> Vec<String> {
        ["", "Price:", price, ""].map(str::to_owned).to_vec()
    }

    #[test]
    fn a_listing_tells_the_price_of_one() {
        assert_eq!(listed(&lore(" - ✔ 12,288² (3¼²)")), Some(12_288));
        assert_eq!(listed(&lore(" - 64 x ✖ 1,024²")), Some(1024));
        assert_eq!(listed(&lore(" - 500² ✮ 485²")), Some(500));
        assert_eq!(listed(&["Price: a lot".to_owned()]), None);
    }

    #[test]
    fn the_lowest_price_of_the_last_day_is_kept() {
        let mut market = Market::default();
        for (price, day) in [(100, 5), (90, 5), (95, 5)] {
            market.saw("Warp", price, day);
        }
        assert_eq!(market.note("Warp", 5).as_deref(), Some("Market: 1eb 26e (today)"));
        market.saw("Warp", 262_144 + 3 * 4096, 8);
        let again = Market::load(&market.save());
        assert_eq!(again.note("Warp", 10).as_deref(), Some("Market: 1stx 3le (2 days ago)"));
        assert_eq!(again.note("Other", 10), None);
    }

    #[test]
    fn todays_price_lines_are_read() {
        let lore = |line: &str| ["\u{E00A} Price".to_owned(), line.to_owned()];
        assert_eq!(lot(&lore("\u{F001} 2 x 16,262² (3²½ 62²)")), Some((2, 16_262)));
        assert_eq!(lot(&lore("\u{F001} 878² (13²½ 46²)")), Some((1, 878)));
    }
}
