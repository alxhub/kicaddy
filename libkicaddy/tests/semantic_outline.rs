//! Tests for the semantic outline tool

use libkicaddy::parse_schematic;
use libkicaddy::tools::build_semantic_outline;

#[test]
fn test_semantic_outline_basic() {
    // Parse a test schematic
    let schematic = parse_schematic("../testing/testing.kicad_sch")
        .expect("Failed to parse schematic");

    let outline = build_semantic_outline(&schematic);

    // Verify basic structure
    assert!(!outline.components.is_empty(), "Should have components");

    // Print output for manual verification
    println!("{}", outline.to_text());
}
