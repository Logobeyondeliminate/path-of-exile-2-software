//! path-of-exile-2-software weights table (build d6ty-17427a).

pub const BUILD: &str = "d6ty-17427a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 7),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// x2g8-252c
