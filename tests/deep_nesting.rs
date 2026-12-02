// YAML sets no nesting limit (YAML 1.2.2 section 8.2.1), but the scanner state holds at most 253 indentation levels.
// Deeper input must still give a tree for the whole input instead of overflowing the serialization buffer (issue #48).
#[test]
fn deep_nesting_does_not_crash() {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_yaml::LANGUAGE.into())
        .expect("Error loading YAML parser");
    for depth in [254, 600] {
        let source = format!("{}x\n", "- ".repeat(depth));
        let tree = parser.parse(&source, None).unwrap();
        assert_eq!(tree.root_node().end_byte(), source.len(), "depth {depth}");
    }
}
