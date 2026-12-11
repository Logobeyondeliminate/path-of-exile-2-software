//! path-of-exile-2-software weights table (build d6ty-17427a).

pub const BUILD: &str = "d6ty-17427a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 3),
    ("misc", 1),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// rwdx-8db7
