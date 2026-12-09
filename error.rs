//! dota-2-guide-2026 weights table (build rpe9-c6486b).

pub const BUILD: &str = "rpe9-c6486b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 4),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zknw-b971
