// CR LF is one line break (YAML 1.2.2 section 5.4), so block scalars must parse the same with CR LF line ends as with
// LF. The scanner counts CR and LF separately; these inputs check the block scalar indentation rules (8.1.1.1, 6.1)
// with CR LF.
fn has_error(source: &str) -> bool {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_yaml::LANGUAGE.into())
        .expect("Error loading YAML parser");
    let tree = parser.parse(source, None).unwrap();
    assert_eq!(tree.root_node().end_byte(), source.len(), "{source:?}");
    tree.root_node().has_error()
}

#[test]
fn invalid_block_scalar_indentation_with_crlf() {
    for source in [
        "block scalar: >\r\n \r\n  \r\n   \r\n invalid\r\n",
        "empty block scalar: >\r\n \r\n  \r\n   \r\n # comment\r\n",
        "---\r\nblock scalar: |\r\n     \r\n  more spaces at the beginning\r\n  are invalid\r\n",
        "foo: |\r\n\t\r\nbar: 1\r\n",
    ] {
        assert!(has_error(source), "{source:?}");
    }
}

#[test]
fn valid_block_scalars_with_crlf() {
    for source in [
        "a: |\r\n \r\n  \r\n  x\r\n   y\r\nb: 1\r\n",
        "a: |\r\n  \tx\r\n  y\r\nb: 1\r\n",
        "a: |2\r\n   \r\n  x\r\nb: 1\r\n",
        "a: |\r\n   \r\n \r\nb: 1\r\n",
        "a: |\r\n  x\r\n# trail\r\n\t# more\r\nb: 1\r\n",
    ] {
        assert!(!has_error(source), "{source:?}");
    }
}
