use crate::UnitCode;

/// A unit every service knows without registering it, with its display names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StandardUnit {
    pub code: &'static str,
    pub name_de: &'static str,
    pub name_en: &'static str,
}

const fn unit(code: &'static str, name_de: &'static str, name_en: &'static str) -> StandardUnit {
    StandardUnit {
        code,
        name_de,
        name_en,
    }
}

/// The fixed standard units in display order: counts, packages, mass, length, area, volume,
/// time, a flat rate (`LS`, the UN/ECE lump sum) and a few measures used by article attributes. Codes never change once published.
pub const STANDARD_UNITS: &[StandardUnit] = &[
    unit("EA", "Stück", "Piece"),
    unit("SET", "Satz", "Set"),
    unit("PAIR", "Paar", "Pair"),
    unit("PACK", "Packung", "Pack"),
    unit("BOX", "Schachtel", "Box"),
    unit("CASE", "Karton", "Case"),
    unit("BAG", "Beutel", "Bag"),
    unit("ROLL", "Rolle", "Roll"),
    unit("PAL", "Palette", "Pallet"),
    unit("G", "Gramm", "Gram"),
    unit("KG", "Kilogramm", "Kilogram"),
    unit("T", "Tonne", "Tonne"),
    unit("MM", "Millimeter", "Millimetre"),
    unit("CM", "Zentimeter", "Centimetre"),
    unit("M", "Meter", "Metre"),
    unit("M2", "Quadratmeter", "Square metre"),
    unit("M3", "Kubikmeter", "Cubic metre"),
    unit("ML", "Milliliter", "Millilitre"),
    unit("L", "Liter", "Litre"),
    unit("MIN", "Minute", "Minute"),
    unit("H", "Stunde", "Hour"),
    unit("DAY", "Tag", "Day"),
    unit("LS", "Pauschal", "Flat rate"),
    unit("PCT", "Prozent", "Percent"),
    unit("V", "Volt", "Volt"),
    unit("KW", "Kilowatt", "Kilowatt"),
];

impl StandardUnit {
    /// The standard unit with this code, if it is one.
    pub fn find(code: &str) -> Option<&'static StandardUnit> {
        STANDARD_UNITS.iter().find(|unit| unit.code == code)
    }

    /// The name in `language` (a BCP 47 tag such as `de` or `de-AT`); English otherwise.
    pub fn name(&self, language: &str) -> &'static str {
        let primary = language.split(['-', '_']).next().unwrap_or_default();
        if primary.eq_ignore_ascii_case("de") {
            self.name_de
        } else {
            self.name_en
        }
    }
}

impl UnitCode {
    /// The standard unit behind this code; `None` for units an owner registered itself.
    pub fn standard(&self) -> Option<&'static StandardUnit> {
        StandardUnit::find(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn codes_are_valid_and_unique() {
        let mut seen = BTreeSet::new();
        for unit in STANDARD_UNITS {
            assert!(unit.code.parse::<UnitCode>().is_ok(), "{}", unit.code);
            assert!(seen.insert(unit.code), "duplicate {}", unit.code);
            assert!(!unit.name_de.is_empty() && !unit.name_en.is_empty());
        }
    }

    #[test]
    fn names_follow_the_language() {
        let case = StandardUnit::find("CASE").unwrap();
        assert_eq!(case.name("de"), "Karton");
        assert_eq!(case.name("de-AT"), "Karton");
        assert_eq!(case.name("en"), "Case");
        assert_eq!(case.name("fr"), "Case");
        assert_eq!(
            "EA".parse::<UnitCode>()
                .unwrap()
                .standard()
                .unwrap()
                .name("de"),
            "Stück"
        );
        assert!("SYN_FINE".parse::<UnitCode>().unwrap().standard().is_none());
    }
}
