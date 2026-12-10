//! Interface zoom of the app window (Cmd/Ctrl + «+», «-», «0» and the View menu): the fixed steps, the next step from the current
//! one, and the text kept between sessions. Pure logic; the window side is `zoom_app.rs` in the binary.

/// The zoom factors the keys walk through (1.0 = actual size).
pub const STEPS: [f64; 12] = [
    0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

/// The next level: `"in"` goes up one step, `"out"` down one, anything else («reset») back to 1.0.
pub fn next(current: f64, action: &str) -> f64 {
    // nearest step to the current level, so a hand-edited value still moves by one step
    let at = STEPS
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - current).abs().total_cmp(&(b.1 - current).abs()))
        .map_or(4, |(i, _)| i);
    match action {
        "in" => STEPS[(at + 1).min(STEPS.len() - 1)],
        "out" => STEPS[at.saturating_sub(1)],
        _ => 1.0,
    }
}

/// The saved level; a missing, damaged or out-of-range text gives 1.0.
pub fn parse(text: &str) -> f64 {
    match text.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && (STEPS[0]..=STEPS[STEPS.len() - 1]).contains(&v) => v,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_walk_and_stop_at_the_ends() {
        assert_eq!(next(1.0, "in"), 1.1);
        assert_eq!(next(1.0, "out"), 0.9);
        assert_eq!(next(3.0, "in"), 3.0);
        assert_eq!(next(0.5, "out"), 0.5);
        assert_eq!(next(2.0, "reset"), 1.0);
    }

    #[test]
    fn a_value_between_steps_moves_from_the_nearest() {
        assert_eq!(next(1.12, "in"), 1.25);
    }

    #[test]
    fn damaged_text_gives_actual_size() {
        assert_eq!(parse("1.25\n"), 1.25);
        assert_eq!(parse("abc"), 1.0);
        assert_eq!(parse("99"), 1.0);
        assert_eq!(parse("NaN"), 1.0);
    }
}
