//! When the player sprints. A mod that hears of movement has the game's own double tap and running
//! on switched off, so both are done here.

/// In ticks, as the game has it.
const DOUBLE_TAP: u8 = 7;
/// A sprint asked for this many ticks ago should have started.
const STARTS: u8 = 3;

#[derive(Default)]
pub struct Run {
    forward: bool,
    /// How long a second tap still counts.
    left: u8,
    on: bool,
    asked: u8,
}

impl Run {
    /// Call each tick. `key` is the sprint key, `running` whether the player sprints now.
    pub fn tick(&mut self, forward: bool, key: bool, running: bool) -> bool {
        let pressed = !std::mem::replace(&mut self.forward, forward) && forward;
        if pressed && self.left > 0 {
            (self.on, self.asked) = (true, 0);
        }
        self.left = if pressed { DOUBLE_TAP } else { self.left.saturating_sub(1) };
        if key {
            (self.on, self.asked) = (true, 0);
        }
        self.asked = self.asked.saturating_add(1);
        // A wall or hunger ends it until the player asks again.
        self.on &= forward && (running || self.asked <= STARTS);
        self.on || key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_taps_run_until_let_go_or_stopped() {
        let mut run = Run::default();
        assert!(!run.tick(true, false, false) && !run.tick(false, false, false));
        assert!(run.tick(true, false, false));
        assert!((0..20).all(|_| run.tick(true, false, true)));
        assert!(!run.tick(true, false, false) && !run.tick(true, false, false));
        run.tick(false, false, false);
        (0..DOUBLE_TAP).for_each(|_| assert!(!run.tick(false, false, false)));
        assert!(!run.tick(true, false, false));
    }

    #[test]
    fn the_key_starts_a_run_that_goes_on() {
        let mut run = Run::default();
        assert!(run.tick(true, true, false) && run.tick(true, false, true));
        assert!(!run.tick(false, false, true));
    }
}
