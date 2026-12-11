#[cfg(test)]
mod tests {
    use duck_bn_json_formatter::format_bytes;
    fn format(text: &str) -> String {
        String::from_utf8(format_bytes(text.as_bytes()).unwrap()).unwrap()
    }

    /// The top level and its children wrap, short nested values stay on one line, and an empty
    /// collection gets two spaces, like `[  ]` from json_formatter.
    #[test]
    fn wraps_top_levels_and_keeps_short_values_inline() {
        let text = r#"[{"id":"a","xs":[1,2],"o":{"k":[]},"e":{}}]"#;
        let expected = "[\n  {\n    \"id\": \"a\",\n    \"xs\": [ 1, 2 ],\n    \"o\": { \"k\": [  ] },\n    \"e\": {  },\n  },\n]\n";
        pretty_assertions::assert_eq!(format(text), expected);
    }

    /// A nested array of 25 five-letter strings is longer than 120 bytes on one line, so it wraps.
    #[test]
    fn wraps_long_nested_values() {
        let items = vec!["\"abcde\""; 25].join(",");
        let formatted = format(&format!(r#"[{{"xs":[{items}]}}]"#));
        assert!(
            formatted.contains("\"xs\": [\n      \"abcde\",\n"),
            "{formatted}"
        );
    }

    /// A 2x2 "rows" grid wraps although it is short, and its object stays on one line around it.
    /// The expected text is the output of json_formatter for the same input.
    #[test]
    fn wraps_rows_with_more_than_one_row() {
        let formatted = format(r#"[{"object":{"rows":[". ",". "],"x":1}}]"#);
        pretty_assertions::assert_eq!(
            formatted,
            "[\n  {\n    \"object\": { \"rows\": [\n        \". \",\n        \". \",\n      ], \"x\": 1 },\n  },\n]\n"
        );
    }

    /// Doubles print with six decimals and lose trailing zeros, integers lose `-` on zero, and
    /// string escapes stay as written.
    #[test]
    fn rewrites_numbers_and_keeps_strings() {
        pretty_assertions::assert_eq!(
            format(r#"[1.50,0.1234567,-0,2.0,"a\/b",]"#),
            "[\n  1.5,\n  0.123457,\n  0,\n  2.0,\n  \"a\\/b\",\n]\n"
        );
    }

    /// Trailing commas are added.
    #[test]
    fn adds_trailing_commas() {
        pretty_assertions::assert_eq!(format("[1,]"), "[\n  1,\n]\n");
    }

    /// Comments are allowed, even in plain .json files
    #[test]
    fn permits_comments() {
        let test1 = r#"
// Comment here
[ // Comment here
    { // Comment here
        "id": "test_obj", // Comment
    }, // Comment here
] // Comment here
        "#;
        let test_result = r#"
// Comment here
[
  // Comment here
  {
    // Comment here
    "id": "test_obj",
    // Comment
  },
  // Comment here
]
// Comment here
"#
        .trim_start_matches('\n');
        pretty_assertions::assert_str_eq!(format(test1), test_result)
    }
}
