//! The overlays fed by boss bars, labels and chat, and the timers.
use crate::feeds::{self, Bombs, Gauge, Label, Mob, Tower};
use crate::paint::{GOLD, GREY, WHITE, faded, outlined};
use crate::rules::Stat;
use crate::settings::{number, on};
use crate::styled::coded;
use mod_api::{ClientHost, DrawContext, GuiDraw};
use std::collections::{BTreeMap, VecDeque};

const MINUTE: u64 = 60_000;
const NOTICE: u64 = 3000;
const LINE: f32 = 10.0;

#[derive(Default)]
pub struct Live {
    pub bombs: Bombs,
    pub world: String,
    pub watch: Watch,
    pub mob: Option<Mob>,
    gauges: Vec<(Gauge, f32)>,
    tower: Option<Tower>,
    /// By the entity that carries the label: name, seconds and when it said so.
    totems: BTreeMap<i32, (String, u32, u64)>,
    kills: VecDeque<(u64, u64)>,
    counted: BTreeMap<i32, u64>,
    notices: VecDeque<(String, u64)>,
    dead: bool,
}

/// A stopwatch of the player's own.
#[derive(Default)]
pub struct Watch {
    since: Option<u64>,
    kept: u64,
}

impl Watch {
    pub fn toggle(&mut self, now: u64) {
        match self.since.take() {
            Some(since) => self.kept += now.saturating_sub(since),
            None => self.since = Some(now),
        }
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn shown(&self, now: u64) -> Option<u64> {
        let total = self.kept + self.since.map_or(0, |since| now.saturating_sub(since));
        (self.since.is_some() || total > 0).then_some(total)
    }
}

pub fn clock(seconds: u64) -> String {
    match seconds / 3600 {
        0 => format!("{}:{:02}", seconds / 60, seconds % 60),
        hours => format!("{hours}:{:02}:{:02}", seconds / 60 % 60, seconds % 60),
    }
}

impl Live {
    /// What outlives a change of world.
    pub fn kept(self) -> Self {
        Self { bombs: self.bombs, watch: self.watch, ..Self::default() }
    }

    pub fn say(&mut self, line: String, now: u64) {
        const MOST: usize = 3;
        self.notices.retain(|(old, _)| *old != line);
        self.notices.push_back((line, now + NOTICE));
        while self.notices.len() > MOST {
            self.notices.pop_front();
        }
    }

    pub fn label(&mut self, entity: i32, text: &str, own: &str, now: u64) {
        match feeds::label(text, own) {
            Some(Label::Totem { name, seconds }) => {
                self.totems.insert(entity, (name, seconds, now));
            }
            // One label is sent again as it moves and fades.
            Some(Label::Kill { xp }) if self.counted.insert(entity, now).is_none() => self.kills.push_back((now, xp)),
            _ => {}
        }
    }

    /// Reads the boss bars and tab list. True when the player has just died.
    pub fn look(&mut self, host: &dyn ClientHost, now: u64) -> bool {
        let session = host.client_session();
        if let Some(world) = session
            .client_tab_list()
            .and_then(|tab| tab.entries.iter().find_map(|entry| feeds::world(&coded(&entry.display))))
        {
            self.world = world;
        }
        self.gauges.clear();
        (self.mob, self.tower) = (None, None);
        let mut dead = false;
        for bar in session.client_boss_bars().unwrap_or_default() {
            let title = coded(&bar.name);
            if let Some(gauge) = feeds::gauge(&title) {
                self.gauges.push((gauge, bar.progress));
            } else if let Some(tower) = feeds::tower(&title) {
                self.tower = Some(tower);
            } else if let Some(mob) = feeds::mob(&title) {
                self.mob = Some(mob);
            } else {
                self.bombs.see(&title, &self.world, now);
                dead |= feeds::is_death(&title);
            }
        }
        self.bombs.forget_old(now);
        self.totems.retain(|_, (_, seconds, seen)| now < *seen + u64::from(*seconds) * 1000 + 1000);
        self.kills.retain(|(at, _)| at + MINUTE > now);
        self.counted.retain(|_, at| *at + MINUTE > now);
        self.notices.retain(|(_, until)| *until > now);
        dead && !std::mem::replace(&mut self.dead, dead)
    }

    /// The column at the left, from `y` down. Gives the next free line.
    pub fn draw_column(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mut y: f32, now: u64) -> f32 {
        let mut line = |draw: &mut dyn DrawContext, text: &str, colour: u32| {
            draw.text(text, [4.0, y], colour, true);
            y += LINE;
        };
        if on(host, "totems") {
            for (name, seconds, seen) in self.totems.values() {
                let left = (seen + u64::from(*seconds) * 1000).saturating_sub(now) / 1000;
                line(draw, &format!("{name} {}", clock(left)), 0xFFE0_A0F0);
            }
        }
        if on(host, "bombs") {
            for bomb in self.bombs.0.iter().take(number(host, "bombs_most") as usize) {
                let here = bomb.world == self.world;
                let left = clock(bomb.until.saturating_sub(now) / 1000);
                line(draw, &format!("{} {} {left}", bomb.world, bomb.kind.name()), if here { GOLD } else { WHITE });
            }
        }
        if on(host, "combat_xp") && !self.kills.is_empty() {
            let xp: u64 = self.kills.iter().map(|(_, xp)| xp).sum();
            line(draw, &format!("{} kills, {} XP a minute", self.kills.len(), feeds::short(xp as f64)), 0xFF90_E0FF);
        }
        if let Some(time) = self.watch.shown(now) {
            line(draw, &format!("{}.{}", clock(time / 1000), time / 100 % 10), GOLD);
        }
        if on(host, "info") {
            let session = host.client_session();
            let fps = session.client_frame_stats().map_or(0, |stats| stats.fps.round() as u32);
            let ping = session.client_latency().unwrap_or(0);
            line(draw, &format!("{} {fps} FPS {ping} ms", self.world), GREY);
        }
        y
    }

    /// Class bars, the mob or tower under attack and notices, stacked up from the hotbar.
    pub fn draw_middle(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext) {
        const WIDTH: f32 = 90.0;
        const STEP: f32 = 13.0;
        let [width, height] = draw.size();
        let mut y = height - 78.0;
        if on(host, "ability_bars") {
            for (gauge, progress) in &self.gauges {
                let x = ((width - WIDTH) / 2.0).round();
                draw.fill([x - 1.0, y - 1.0, WIDTH + 2.0, 11.0], 0xA000_0000);
                let share = gauge.share.unwrap_or(*progress).clamp(0.0, 1.0);
                draw.fill([x, y, WIDTH * share, 9.0], gauge.colour);
                let text = if gauge.value.contains(gauge.name) || gauge.name == "Mantra" { gauge.value.clone() } else { format!("{} {}", gauge.name, gauge.value) };
                outlined(draw, &text, [width / 2.0, y + 5.0], 0.8, 0xFF_FFFF, 1.0);
                y -= STEP;
            }
        }
        let mut lines: Vec<(String, u32)> = Vec::new();
        if on(host, "tower")
            && let Some(tower) = &self.tower
        {
            let [low, high] = tower.hits.map(feeds::short);
            lines.push((format!("{}: {} health, hits {low}-{high} a second", tower.place, feeds::short(tower.health)), 0xFF_A0A0));
        }
        lines.extend(self.notices.iter().map(|(line, _)| (line.clone(), 0xFF_9060)));
        for (line, colour) in lines {
            outlined(draw, &line, [width / 2.0, y + 5.0], 1.0, colour, 1.0);
            y -= STEP;
        }
    }

    pub fn replaces(&self, host: &dyn ClientHost, title: &str) -> bool {
        on(host, "ability_bars") && feeds::gauge(title).is_some()
    }
}

/// A red edge that grows as health falls below the chosen share.
pub fn draw_low_health(host: &dyn ClientHost, draw: &mut dyn DrawContext, health: Stat, now: u64) {
    let limit = number(host, "low_health_at") as f32 / 100.0;
    if limit <= 0.0 || health.now == 0 || health.fraction() >= limit {
        return;
    }
    let pulse = 0.85 + 0.15 * (now as f32 / 250.0).sin();
    let alpha = (0.25 + 0.4 * (1.0 - health.fraction() / limit)) * pulse;
    let [width, height] = draw.size().map(|v| v as i32);
    let depth = height / 5;
    let (strong, clear) = (faded(0xE0_1010, alpha), faded(0xE0_1010, 0.0));
    let _ = draw.gui_paint(&[
        GuiDraw::FillGradient { x0: 0, y0: 0, x1: width, y1: depth, top: strong, bottom: clear },
        GuiDraw::FillGradient { x0: 0, y0: height - depth, x1: width, y1: height, top: clear, bottom: strong },
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stopwatch_keeps_time_over_pauses() {
        let mut watch = Watch::default();
        assert_eq!(watch.shown(5), None);
        watch.toggle(1000);
        watch.toggle(3000);
        assert_eq!(watch.shown(9000), Some(2000));
        watch.toggle(10_000);
        assert_eq!(watch.shown(10_500), Some(2500));
        assert_eq!((clock(65), clock(3661)), ("1:05".into(), "1:01:01".into()));
    }

    #[test]
    fn a_kill_counts_once() {
        let mut live = Live::default();
        for _ in 0..3 {
            live.label(7, "[+100 Combat XP]\n[Me]", "Me", 10);
        }
        live.label(8, "[+50 Combat XP]\n[Me]", "Me", 10);
        assert_eq!(live.kills.iter().map(|k| k.1).sum::<u64>(), 150);
    }
}
