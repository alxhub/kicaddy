//! Core data structures for KiCAD symbol libraries

use serde::{Deserialize, Serialize};

use super::graphics::GraphicItem;
use super::pin::Pin;

// Re-export common types for backwards compatibility
pub use crate::common::{Effects, Font, HorizontalJustify, Justify, Point, Position, Property, VerticalJustify};

/// A complete symbol library file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolLibrary {
    /// Format version (e.g., 20241209)
    pub version: u32,
    /// Generator that created the file
    pub generator: Option<String>,
    /// Generator version
    pub generator_version: Option<String>,
    /// Symbols in the library
    pub symbols: Vec<Symbol>,
}

/// A symbol (component) definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Symbol {
    /// Symbol name/identifier
    pub name: String,
    /// Parent symbol name for inheritance (via `extends` directive)
    pub extends: Option<String>,
    /// Whether to hide pin numbers
    pub pin_numbers_hide: bool,
    /// Pin name offset
    pub pin_names_offset: f64,
    /// Whether to hide pin names
    pub pin_names_hide: bool,
    /// Exclude from simulation
    pub exclude_from_sim: bool,
    /// Include in BOM
    pub in_bom: bool,
    /// Include on board
    pub on_board: bool,
    /// Symbol properties (Reference, Value, Footprint, etc.)
    pub properties: Vec<Property>,
    /// Child graphic units (named like "R_0_1")
    pub units: Vec<SymbolUnit>,
    /// Whether to embed fonts
    pub embedded_fonts: Option<bool>,
}

impl Symbol {
    /// Get a property by name
    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
    }

    /// Get the Reference property value
    pub fn reference(&self) -> Option<&str> {
        self.property("Reference").map(|p| p.value.as_str())
    }

    /// Get the Value property value
    pub fn value(&self) -> Option<&str> {
        self.property("Value").map(|p| p.value.as_str())
    }

    /// Get the Description property value
    pub fn description(&self) -> Option<&str> {
        self.property("Description").map(|p| p.value.as_str())
    }

    /// Get the Footprint property value
    pub fn footprint(&self) -> Option<&str> {
        self.property("Footprint").map(|p| p.value.as_str())
    }

    /// Get the ki_keywords property value
    pub fn keywords(&self) -> Option<&str> {
        self.property("ki_keywords").map(|p| p.value.as_str())
    }

    /// Get all pins across all units
    pub fn pins(&self) -> impl Iterator<Item = &Pin> {
        self.units.iter().flat_map(|u| u.pins.iter())
    }

    /// Get the pins belonging to a specific unit of a multi-unit symbol.
    ///
    /// KiCAD sub-symbol names encode the unit as the middle number, e.g.
    /// `TLV9064_3_1` is unit 3, body style 1. Unit `0` holds graphics/pins
    /// common to every unit, so it is always included. When a unit name can't
    /// be parsed, the unit is included as a conservative fallback (this covers
    /// single-unit symbols whose naming may differ).
    pub fn pins_for_unit(&self, unit: u32) -> impl Iterator<Item = &Pin> {
        self.units
            .iter()
            .filter(move |u| match unit_number_from_name(&u.name) {
                Some(n) => n == unit || n == 0,
                None => true,
            })
            .flat_map(|u| u.pins.iter())
    }
}

/// Extract the unit number from a KiCAD sub-symbol name like `TLV9064_3_1`.
///
/// The name format is `<symbol>_<unit>_<style>`; this returns the `<unit>`
/// component. Returns `None` when the name doesn't have the expected suffix.
pub fn unit_number_from_name(name: &str) -> Option<u32> {
    let last_underscore = name.rfind('_')?;
    let mid_underscore = name[..last_underscore].rfind('_')?;
    name[mid_underscore + 1..last_underscore].parse().ok()
}

/// A symbol unit (graphical representation)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolUnit {
    /// Unit name (e.g., "R_0_1" for symbol "R", unit 0, style 1)
    pub name: String,
    /// Graphic items (rectangles, lines, etc.)
    pub graphics: Vec<GraphicItem>,
    /// Pins in this unit
    pub pins: Vec<Pin>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbol::pin::{Pin, PinElectricalType, PinGraphicStyle, PinName, PinNumber};

    #[test]
    fn test_unit_number_from_name() {
        assert_eq!(unit_number_from_name("TLV9064_1_1"), Some(1));
        assert_eq!(unit_number_from_name("TLV9064_5_1"), Some(5));
        assert_eq!(unit_number_from_name("R_0_1"), Some(0));
        // Symbol names may themselves contain underscores; only the last two
        // underscore-delimited fields are the unit and style.
        assert_eq!(unit_number_from_name("C_Small_US_2_1"), Some(2));
        // Missing the expected suffix.
        assert_eq!(unit_number_from_name("NoSuffix"), None);
        assert_eq!(unit_number_from_name("only_one"), None);
    }

    fn pin_numbered(number: &str) -> Pin {
        Pin {
            electrical_type: PinElectricalType::Input,
            graphic_style: PinGraphicStyle::Line,
            position: Position::new(0.0, 0.0, 0.0),
            length: 2.54,
            name: PinName { name: "~".to_string(), effects: None },
            number: PinNumber { number: number.to_string(), effects: None },
            hide: false,
        }
    }

    fn unit(name: &str, pin_numbers: &[&str]) -> SymbolUnit {
        SymbolUnit {
            name: name.to_string(),
            graphics: Vec::new(),
            pins: pin_numbers.iter().map(|n| pin_numbered(n)).collect(),
        }
    }

    #[test]
    fn test_pins_for_unit_isolates_units() {
        // A quad symbol: units 1-4 each carry their own pins, unit 0 is shared.
        let symbol = Symbol {
            name: "QUAD".to_string(),
            extends: None,
            pin_numbers_hide: false,
            pin_names_offset: 0.0,
            pin_names_hide: false,
            exclude_from_sim: false,
            in_bom: true,
            on_board: true,
            properties: Vec::new(),
            units: vec![
                unit("QUAD_0_1", &["SHARED"]),
                unit("QUAD_1_1", &["1", "2", "3"]),
                unit("QUAD_2_1", &["5", "6", "7"]),
            ],
            embedded_fonts: None,
        };

        // Unit 1's pins plus the shared unit-0 pin, and nothing from unit 2.
        let unit1: Vec<&str> = symbol
            .pins_for_unit(1)
            .map(|p| p.number.number.as_str())
            .collect();
        assert_eq!(unit1, vec!["SHARED", "1", "2", "3"]);

        let unit2: Vec<&str> = symbol
            .pins_for_unit(2)
            .map(|p| p.number.number.as_str())
            .collect();
        assert_eq!(unit2, vec!["SHARED", "5", "6", "7"]);
    }
}
