// Changed by the Andromeda project, 2026: see ANDROMEDA.md.
//! The places offered as the stand-in location, which apps allowed their location privately
//! get (`Permissions::stand_in`).

/// City centers: name, latitude, longitude.
pub const PLACES: [(&str, f64, f64); 14] = [
    ("Kathmandu", 27.7172, 85.3240),
    ("Pokhara", 28.2096, 83.9856),
    ("Delhi", 28.6139, 77.2090),
    ("Dhaka", 23.8103, 90.4125),
    ("Paris", 48.8566, 2.3522),
    ("London", 51.5072, -0.1276),
    ("Berlin", 52.5200, 13.4050),
    ("New York", 40.7128, -74.0060),
    ("San Francisco", 37.7749, -122.4194),
    ("São Paulo", -23.5505, -46.6333),
    ("Tokyo", 35.6812, 139.7671),
    ("Singapore", 1.2903, 103.8520),
    ("Manila", 14.5995, 120.9842),
    ("Sydney", -33.8688, 151.2093),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_valid_coordinates() {
        for (name, lat, lon) in PLACES {
            assert_eq!(
                crate::parse_coordinates(&format!("{lat},{lon}")),
                Some((lat, lon)),
                "{name}"
            );
        }
    }
}
