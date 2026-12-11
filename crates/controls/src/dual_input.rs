//! Input support for the game's dual-button analog actions.

use alloc::{collections::BTreeMap, vec::Vec};

/// Actions read by the workout's two-button lift.
pub const RELEASE_ACTIONS: [usize; 4] = [0x097, 0x098, 0x2c3, 0x2c4];

const ENTER_CONTEXT_MS: u64 = 1_500;
const RELEASE_MS: u64 = 500;

#[derive(Default)]
pub struct DualInput {
    active: bool,
    last_picker_at: Option<u64>,
    armed: bool,
    releasing_since: Option<u64>,
}

impl DualInput {
    /// Recognize the dual-button context after its item picker closes. The actions are shared
    /// with other minigames, so do not enable this behavior from a naked two-button hold.
    pub fn observe(&mut self, now: u64, picker_open: bool, context_inputs: impl FnOnce() -> bool) {
        if picker_open {
            self.last_picker_at = Some(now);
            self.active = false;
            self.cancel_release();
        } else if self.active || self.last_picker_at.is_some_and(|at| now.saturating_sub(at) <= ENTER_CONTEXT_MS) {
            self.active = context_inputs();
            if !self.active {
                self.cancel_release();
            } else {
                self.last_picker_at = None;
            }
        }
    }

    pub fn cancel_context(&mut self) {
        *self = Self::default();
    }

    fn cancel_release(&mut self) {
        self.armed = false;
        self.releasing_since = None;
    }

    /// The game expects the dual-button effort to fade after release. Releasing the native
    /// actions briefly also makes a re-grip a fresh press instead of a stuck hold.
    pub fn release(&mut self, now: u64, automatic: bool, both_down: bool) -> Option<f32> {
        if !self.active || !automatic {
            self.cancel_release();
            return None;
        }
        if both_down {
            self.releasing_since = None;
            self.armed = true;
            return None;
        }
        if !self.armed {
            return None;
        }
        let since = *self.releasing_since.get_or_insert(now);
        let elapsed = now.saturating_sub(since);
        if elapsed >= RELEASE_MS {
            self.cancel_release();
            return None;
        }
        Some(1.0 - elapsed as f32 / RELEASE_MS as f32)
    }
}

/// Remove only the temporary ramp values; native button history remains authoritative.
pub fn end_release(last: &mut BTreeMap<usize, f32>, history: &mut BTreeMap<usize, Vec<(f32, u32)>>) {
    for id in RELEASE_ACTIONS {
        last.remove(&id);
        history.remove(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_button_hold_arms_only_after_context_detection() {
        let mut input = DualInput::default();
        input.observe(100, true, || false);
        input.observe(200, false, || true);
        assert_eq!(input.release(250, true, true), None);
        assert_eq!(input.release(300, true, false), Some(1.0));
        assert_eq!(input.release(550, true, false), Some(0.5));
        assert_eq!(input.release(800, true, false), None);
    }

    #[test]
    fn pressure_or_context_exit_cancels_release() {
        let mut input = DualInput::default();
        input.observe(100, true, || false);
        input.observe(200, false, || true);
        input.release(250, true, true);
        assert_eq!(input.release(300, false, false), None);
        input.observe(400, false, || false);
        assert_eq!(input.release(500, true, false), None);
    }
}
