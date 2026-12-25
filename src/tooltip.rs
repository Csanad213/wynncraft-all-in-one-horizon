//! Tooltips: what is added to an item's lines, and drawing several at once or one that would
//! not fit.
use crate::MOD_ID;
use crate::items::{self, Roll};
use crate::settings::on;
use crate::styled;
use mod_api::client::hud_layout::PoseOp;
use mod_api::text::TextStyle;
use mod_api::{ClientHost, DrawContext, GuiDraw, ItemStack, Tag, Text, TooltipElement};
use std::collections::BTreeMap;

pub const COMPARE_KEY: &str = "compare";
pub const SELECT_KEY: &str = "compare_select";
const LINE: i32 = 10;
/// From the text to the edge of the box around it.
const EDGE: f32 = 4.0;
const BACK: u32 = 0xFF10_0010;
const PLAIN_BORDER: u32 = 0xFF50_00A0;
const GAP: f32 = 14.0;

const SHIFT: u32 = 1;
const CONTROL: u32 = 2;

pub fn text(label: impl Into<String>, colour: &str) -> Text {
    let mut style = TextStyle::default();
    style.color = Some(colour.to_owned());
    style.font = Some("minecraft:default".to_owned());
    style.italic = Some(false);
    Text::literal(label.into()).with_style(style)
}

/// Wynntils' ramp: red, gold at 40 %, yellow at 70 %, green at 90 % and aqua for the best.
fn ramp(quality: f32) -> String {
    const STEPS: [(f32, [f32; 3]); 5] = [
        (0.0, [255.0, 85.0, 85.0]),
        (0.4, [255.0, 170.0, 0.0]),
        (0.7, [255.0, 255.0, 85.0]),
        (0.9, [85.0, 255.0, 85.0]),
        (1.0, [85.0, 255.0, 255.0]),
    ];
    let quality = quality.clamp(0.0, 1.0);
    let next = STEPS.iter().position(|(at, _)| quality <= *at).unwrap_or(4).max(1);
    let ((from, a), (to, b)) = (STEPS[next - 1], STEPS[next]);
    let share = (quality - from) / (to - from);
    let [r, g, b] = [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * share).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Percent,
    Range,
    Chances,
    Internal,
}

fn roll_label(roll: &Roll, detail: Detail, ranges: bool) -> String {
    let percent = (roll.quality * 100.0).round();
    // Without the item's data the roll is read off the dial, so only near.
    let Some(known) = &roll.known else { return format!(" ~{percent}%") };
    let (worst, best) = known.range;
    match detail {
        Detail::Range => format!(" [{worst}, {best}]"),
        Detail::Chances => {
            let [best, up, down] = known.chances.map(|share| share * 100.0);
            format!(" ★{best:.1}% ↑{up:.1}% ↓{down:.1}%")
        }
        Detail::Internal if known.internal.0 == known.internal.1 => format!(" <{}%>", known.internal.0),
        Detail::Internal => format!(" <{}-{}%>", known.internal.0, known.internal.1),
        Detail::Percent if ranges => format!(" {percent}% [{worst}, {best}]"),
        Detail::Percent => format!(" {percent}%"),
    }
}

/// Adds everything the settings ask for to an item's lines, its name first.
pub fn adorn(host: &dyn ClientHost, name: &Text, lines: &mut Vec<Text>) {
    let plain: Vec<String> = lines.iter().map(Text::plain).collect();
    let title = items::clean(&name.plain());
    if on(host, "item_rolls") {
        let held = host.modifiers().bits;
        let detail = match (held & SHIFT != 0, held & CONTROL != 0) {
            (true, true) => Detail::Internal,
            (true, false) => Detail::Range,
            (false, true) => Detail::Chances,
            (false, false) => Detail::Percent,
        };
        let rolls = items::rolls(&name.plain(), &plain);
        for roll in &rolls {
            let label = roll_label(roll, detail, on(host, "item_ranges"));
            lines[roll.line].children.push(text(label, &ramp(roll.quality)));
        }
        if on(host, "item_weights")
            && let Some(score) = crate::web::weighted(&title, &plain)
        {
            let at = plain.iter().rposition(|line| items::clean(line) == title).unwrap_or(0);
            lines[at].children.push(text(format!(" [weighted {:.1}%]", score * 100.0), &ramp(score)));
        }
        if let Some(quality) = items::overall(&rolls) {
            let at = plain.iter().rposition(|line| items::clean(line) == title).unwrap_or(0);
            let label = match quality {
                1.0.. => " [Perfect]".to_owned(),
                0.0 => " [Defective]".to_owned(),
                _ => format!(" [{:.1}%]", quality * 100.0),
            };
            lines[at].children.push(text(label, &ramp(quality)));
        }
    }
    if on(host, "item_guess") && name.plain().contains('\u{E008}') {
        let wide = lines.iter().filter_map(|line| host.text_width(line).ok()).max().unwrap_or(0).max(160);
        lines.extend(guesses(&styled::coded(name), &plain, |line| host.text_width(line).unwrap_or(0) <= wide));
    }
    if on(host, "pouch_sort") && title.ends_with(" Pouch") {
        *lines = sorted_pouch(std::mem::take(lines));
    }
}

/// What an unidentified item can turn out to be, by level.
fn guesses(name: &str, lines: &[String], fits: impl Fn(&Text) -> bool) -> Vec<Text> {
    // Tier, colour, and what identifying costs: a base and so much a level.
    const TIERS: [(char, &str, &str, f32, f32); 5] = [
        ('e', "unique", "#ffff55", 3.0, 0.5),
        ('d', "rare", "#ff55ff", 8.0, 1.2),
        ('b', "legendary", "#55ffff", 12.0, 4.5),
        ('c', "fabled", "#ff5555", 16.0, 8.0),
        ('5', "mythic", "#aa00aa", 90.0, 18.0),
    ];
    let Some((before, kind)) = name.split_once("Unidentified ") else { return Vec::new() };
    let Some((_, code)) = before.rsplit_once('§') else { return Vec::new() };
    let Some((_, tier, colour, base, each)) = TIERS.iter().find(|(c, ..)| code.starts_with(*c)) else { return Vec::new() };
    let Some((low, high)) = lines.iter().find_map(|line| {
        let line = items::clean(line);
        let (low, high) = line.strip_suffix(" Level Range")?.split_once('-')?;
        Some((low.trim().parse().ok()?, high.trim().parse().ok()?))
    }) else {
        return Vec::new();
    };
    let kind = items::clean(kind.split('§').next().unwrap_or_default()).to_lowercase();
    let mut levels: BTreeMap<u32, Vec<&str>> = BTreeMap::new();
    for gear in items::boxed(&kind, tier).filter(|gear| (low..=high).contains(&gear.level)) {
        levels.entry(gear.level).or_default().push(gear.name);
    }
    let mut out = Vec::new();
    if !levels.is_empty() {
        out.push(text("- Possibilities:", "#aaaaaa"));
    }
    for (level, names) in levels {
        let price = base + (level as f32 * each).ceil();
        out.push(text(format!("  Lv. {level} [{price}²]"), "#aaaaaa"));
        let mut row = String::new();
        for name in names {
            let longer = if row.is_empty() { format!("    {name}") } else { format!("{row}, {name}") };
            if !row.is_empty() && !fits(&text(longer.clone(), colour)) {
                out.push(text(std::mem::replace(&mut row, format!("    {name}")), colour));
            } else {
                row = longer;
            }
        }
        out.push(text(row, colour));
    }
    out
}

/// An ingredient pouch with equal stacks added up, best and highest ingredients first.
fn sorted_pouch(lines: Vec<Text>) -> Vec<Text> {
    const COLOURS: [&str; 4] = ["#555555", "#ffff55", "#ff55ff", "#55ffff"];
    let mut found: BTreeMap<_, u32> = BTreeMap::new();
    let mut at = None;
    let mut out = Vec::new();
    for line in lines {
        let plain = items::clean(&line.plain());
        let known = plain.split_once(" x ").and_then(|(count, name)| {
            let (stars, level) = items::ingredient(name)?;
            Some((count.parse::<u32>().ok()?, name.to_owned(), stars, level))
        });
        if let Some((count, name, stars, level)) = known {
            at.get_or_insert(out.len());
            *found.entry((std::cmp::Reverse((stars, level)), name)).or_default() += count;
        } else {
            out.push(line);
        }
    }
    let rows = found.into_iter().map(|((std::cmp::Reverse((stars, _)), name), count)| {
        let mut row = text(format!("{count} x "), "#aaaaaa");
        row.children.push(text(name, COLOURS[stars]));
        row.children.push(text(format!(" {}", "✫".repeat(stars)), COLOURS[stars]));
        row.children.push(text("✫".repeat(3 - stars), COLOURS[0]));
        row
    });
    let at = at.unwrap_or(out.len());
    out.splice(at..at, rows);
    out
}

/// The lines F3+H adds: the item's id, its component count and its damage.
pub fn is_technical(line: &str) -> bool {
    let id = line.split_once(':').is_some_and(|(space, path)| {
        let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_/.-".contains(c));
        word(space) && word(path)
    });
    id || line.ends_with(" component(s)") || line.starts_with("Durability: ")
}

/// One tooltip ready to draw.
pub struct Sheet {
    lines: Vec<Text>,
    border: u32,
    size: [i32; 2],
}

impl Sheet {
    pub fn new(host: &dyn ClientHost, lines: Vec<Text>, stack: Option<&ItemStack>) -> Self {
        let width = lines.iter().filter_map(|line| host.text_width(line).ok()).max().unwrap_or(0);
        let height = lines.len() as i32 * LINE;
        Self { lines, border: stack.and_then(border).unwrap_or(PLAIN_BORDER), size: [width, height] }
    }

    /// The whole tooltip of a stack that isn't under the mouse, with a line above it.
    pub fn of(host: &dyn ClientHost, stack: &ItemStack, tag: &str) -> Self {
        let name = stack.display_name(host).unwrap_or_else(|| Text::literal(""));
        let mut lines = vec![name.clone()];
        lines.extend(stack.lore(host));
        adorn(host, &name, &mut lines);
        if !tag.is_empty() {
            lines.insert(0, text(tag, "#ffff55"));
        }
        Self::new(host, lines, Some(stack))
    }

    /// A line below the tooltip.
    pub fn hint(&mut self, host: &dyn ClientHost, line: &str) {
        let line = text(line, "#55ffff");
        self.size[0] = self.size[0].max(host.text_width(&line).unwrap_or(0));
        self.size[1] += LINE;
        self.lines.push(line);
    }

    pub fn tag(&mut self, host: &dyn ClientHost, tag: &str) {
        self.lines.insert(0, text(tag, "#ffff55"));
        self.size = [self.size[0].max(host.text_width(&self.lines[0]).unwrap_or(0)), self.size[1] + LINE];
    }

    pub fn height(&self) -> i32 {
        self.size[1]
    }

    fn draw(self, draw: &mut dyn DrawContext, [x, y]: [f32; 2], scale: f32) {
        let [w, h] = self.size;
        let [w, h] = [w as f32 * scale, h as f32 * scale];
        for (edge, colour) in [(EDGE + 1.0, BACK), (EDGE, self.border), (EDGE - 1.0, BACK)] {
            draw.fill([x - edge, y - edge, w + 2.0 * edge, h + 2.0 * edge], colour);
        }
        let mut ops = vec![GuiDraw::Push(vec![PoseOp::Translate(x, y), PoseOp::Scale(scale, scale)])];
        for (row, line) in self.lines.into_iter().enumerate() {
            ops.push(GuiDraw::Text { text: line, x: 0, y: row as i32 * LINE, color: u32::MAX, shadow: true });
        }
        ops.push(GuiDraw::Pop);
        let _ = draw.gui_paint(&ops);
    }
}

/// The rarity's colour, from the tooltip style Wynncraft gives the item.
fn border(stack: &ItemStack) -> Option<u32> {
    let Tag::String(style) = stack.components()?.as_nbt().get(&"minecraft:tooltip_style".into())? else { return None };
    let style = style.to_string_lossy();
    let rarity = style.rsplit(':').next()?.trim_end_matches("_shiny");
    Some(match rarity {
        "normal" => 0xFFFF_FFFF,
        "unique" => 0xFFFF_FF55,
        "rare" => 0xFFFF_55FF,
        "legendary" => 0xFF55_FFFF,
        "fabled" => 0xFFFF_5555,
        "mythic" => 0xFFAA_00AA,
        "crafted" => 0xFF00_AAAA,
        _ => return None,
    })
}

/// Tooltips side by side in the middle of the screen, shrunk until they fit.
pub fn draw_row(draw: &mut dyn DrawContext, sheets: Vec<Sheet>, screen: [f32; 2]) {
    let wide: i32 = sheets.iter().map(|sheet| sheet.size[0]).sum();
    let high = sheets.iter().map(|sheet| sheet.size[1]).max().unwrap_or(1).max(1);
    let gaps = (sheets.len() + 1) as f32 * GAP;
    let scale = ((screen[0] - gaps) / wide.max(1) as f32).min((screen[1] - 2.0 * GAP) / high as f32).min(1.0);
    let mut x = (screen[0] - wide as f32 * scale - gaps) / 2.0 + GAP;
    for sheet in sheets {
        let [w, h] = sheet.size.map(|side| side as f32 * scale);
        sheet.draw(draw, [x, (screen[1] - h) / 2.0], scale);
        x += w + GAP;
    }
}

/// A tooltip too tall for the screen, shrunk and beside the mouse.
/// Beside the mouse as the game draws tooltips, made smaller only when it wouldn't fit.
pub fn draw_beside(draw: &mut dyn DrawContext, sheet: Sheet, mouse: [f32; 2], screen: [f32; 2]) {
    let edge = EDGE + 1.0;
    if sheet.size[1] as f32 + 2.0 * edge > screen[1] {
        return draw_fitted(draw, sheet, mouse, screen);
    }
    let [wide, tall] = sheet.size.map(|side| side as f32);
    let right = mouse[0] + 12.0;
    let x = if right + wide + edge > screen[0] { (mouse[0] - 12.0 - wide).max(edge) } else { right };
    sheet.draw(draw, [x, (mouse[1] - 12.0).clamp(edge, screen[1] - edge - tall)], 1.0);
}

pub fn draw_fitted(draw: &mut dyn DrawContext, sheet: Sheet, mouse: [f32; 2], screen: [f32; 2]) {
    let edge = EDGE + 1.0;
    let scale = (screen[1] - 2.0 * edge) / sheet.size[1] as f32;
    let wide = sheet.size[0] as f32 * scale;
    let right = mouse[0] + 12.0;
    let x = if right + wide + edge > screen[0] { (mouse[0] - 12.0 - wide).max(edge) } else { right };
    sheet.draw(draw, [x, edge], scale);
}

/// The lines of a tooltip that is only text.
pub fn only_text(elements: &[TooltipElement]) -> Option<Vec<Text>> {
    elements
        .iter()
        .map(|element| match element {
            TooltipElement::Text(line, _) => Some(line.clone()),
            TooltipElement::Image(_) => None,
        })
        .collect()
}

pub fn comparing(host: &dyn ClientHost) -> bool {
    host.mod_key(MOD_ID, COMPARE_KEY).is_some_and(|(key, _)| host.is_key_down(&key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(lines: &[Text]) -> Vec<String> {
        lines.iter().map(Text::plain).collect()
    }

    #[test]
    fn a_box_lists_what_it_can_be_by_level() {
        let lore = vec!["\u{CFFFF}70-75 Level Range".to_owned()];
        let lines = plain(&guesses("§f\u{E008}\u{D0002}§bUnidentified Boots", &lore, |_| true));
        assert_eq!(lines[0], "- Possibilities:");
        let level = lines.iter().position(|line| line.starts_with("  Lv. 73 [341²]")).unwrap();
        assert!(lines[level + 1].contains("Passus Lux"), "{lines:?}");
        assert!(guesses("§f\u{E008}§bUnidentified Boots", &[], |_| true).is_empty());
    }

    #[test]
    fn a_pouch_is_added_up_and_sorted() {
        let line = |s: &str| Text::literal(s.to_owned());
        let lines = ["Pouch", "2 x Acid Magma", "1 x Accursed Effigy", "3 x Acid Magma", "1 x Some Junk"];
        let sorted = plain(&sorted_pouch(lines.map(line).to_vec()));
        assert_eq!(sorted, ["Pouch", "1 x Accursed Effigy ✫✫✫", "5 x Acid Magma ✫✫✫", "1 x Some Junk"]);
    }

    #[test]
    fn only_technical_lines_are_hidden() {
        assert!(is_technical("minecraft:potion") && is_technical("11 component(s)"));
        assert!(!is_technical("Quest: Reincarnation") && !is_technical("Combat Level 75"));
    }

    #[test]
    fn the_ramp_ends_on_wynntils_colours() {
        assert_eq!([0.0, 0.4, 0.9, 1.0].map(ramp), ["#ff5555", "#ffaa00", "#55ff55", "#55ffff"]);
    }
}
