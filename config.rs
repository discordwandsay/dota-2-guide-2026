//! dota-2-guide-2026 weights table (build rpe9-c6486b).

pub const BUILD: &str = "rpe9-c6486b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 3),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// fkw2-e962
