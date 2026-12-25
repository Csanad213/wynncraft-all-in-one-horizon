//! The player's own lists: words that raise an alert, words that hide a message, players to hide.
//! After WynnExtras' chat notifier, chat blocker and player hider (GPL-3.0).
use crate::party::is_player_name;

#[derive(Default, Debug, PartialEq)]
pub struct Words {
    /// What to look for, and what to show.
    alerts: Vec<(String, String)>,
    hidden: Vec<String>,
    players: Vec<String>,
    pub changed: bool,
}

pub const USAGE: &str = "/wynntils alert <words> | <shown>, /wynntils hide <words>, /wynntils hideplayer <name>, /wynntils lists, /wynntils want <number> <item>. Say one again to take it back.";

/// Takes the entry out when it is there, puts it in when it isn't. True when it is now in.
fn toggle<T: PartialEq>(list: &mut Vec<T>, entry: T) -> bool {
    match list.iter().position(|old| *old == entry) {
        Some(at) => {
            list.remove(at);
            false
        }
        None => {
            list.push(entry);
            true
        }
    }
}

impl Words {
    pub fn load(text: &str) -> Self {
        let mut words = Self::default();
        for line in text.lines() {
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["alert", word, shown] => words.alerts.push((word.to_owned(), shown.to_owned())),
                ["hide", word] => words.hidden.push(word.to_owned()),
                ["player", name] => words.players.push(name.to_owned()),
                _ => {}
            }
        }
        words
    }

    pub fn save(&self) -> String {
        let alerts = self.alerts.iter().map(|(word, shown)| format!("alert\t{word}\t{shown}"));
        let hidden = self.hidden.iter().map(|word| format!("hide\t{word}"));
        let players = self.players.iter().map(|name| format!("player\t{name}"));
        alerts.chain(hidden).chain(players).collect::<Vec<_>>().join("\n")
    }

    /// Carries out what follows `/wynntils `. None when it is no order of this kind.
    pub fn order(&mut self, order: &str) -> Option<String> {
        let (verb, rest) = order.trim().split_once(' ').unwrap_or((order.trim(), ""));
        let rest = rest.replace('\t', " ");
        let word = rest.trim().to_lowercase();
        let on = |is: bool| if is { "on" } else { "off" };
        let answer = match verb {
            "alert" if !word.is_empty() => {
                let (word, shown) = rest.split_once('|').unwrap_or((&rest, &rest));
                let (word, shown) = (word.trim().to_lowercase(), shown.trim().to_owned());
                if word.is_empty() || shown.is_empty() {
                    return Some(USAGE.to_owned());
                }
                let before = self.alerts.len();
                self.alerts.retain(|(old, _)| *old != word);
                if before == self.alerts.len() {
                    self.alerts.push((word.clone(), shown));
                }
                format!("Messages with \"{word}\" raise an alert: {}", on(self.alerts.len() > before))
            }
            "hide" if !word.is_empty() => format!("Messages with \"{word}\" are hidden: {}", on(toggle(&mut self.hidden, word.clone()))),
            "hideplayer" if is_player_name(rest.trim()) => format!("Hiding {}: {}", rest.trim(), on(toggle(&mut self.players, word))),
            "lists" => {
                let alerts: Vec<&str> = self.alerts.iter().map(|(word, _)| word.as_str()).collect();
                let show = |list: &[&str]| if list.is_empty() { "none".to_owned() } else { list.join(", ") };
                let plain = |list: &[String]| show(&list.iter().map(String::as_str).collect::<Vec<_>>());
                return Some(format!("Alerts: {}. Hidden words: {}. Hidden players: {}.", show(&alerts), plain(&self.hidden), plain(&self.players)));
            }
            "alert" | "hide" | "hideplayer" | "help" => return Some(USAGE.to_owned()),
            _ => return None,
        };
        self.changed = true;
        Some(answer)
    }

    pub fn alert(&self, line: &str) -> Option<&str> {
        let line = line.to_lowercase();
        self.alerts.iter().find(|(word, _)| line.contains(word)).map(|(_, shown)| shown.as_str())
    }

    pub fn hides(&self, line: &str) -> bool {
        let line = line.to_lowercase();
        self.hidden.iter().any(|word| line.contains(word))
    }

    pub fn hides_player(&self, name: &str) -> bool {
        self.players.iter().any(|player| player.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_changed_by_command_and_survive_saving() {
        let mut words = Words::default();
        words.order("alert Selling Warp | SHOP");
        words.order("hide gg");
        words.order("hideplayer Some_One");
        assert_eq!((words.alert("[Shout] selling warp 4"), words.hides("GG all"), words.hides_player("some_one")), (Some("SHOP"), true, true));
        let mut again = Words::load(&words.save());
        again.changed = true;
        assert_eq!(again, words);
        words.order("hide gg");
        assert!(!words.hides("gg"));
        assert_eq!(words.order("go 1 2 3"), None);
        assert_eq!(words.order("hide ").as_deref(), Some(USAGE));
    }
}
