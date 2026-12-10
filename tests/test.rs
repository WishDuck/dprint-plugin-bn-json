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
        let expected = "[\n  {\n    \"id\": \"a\",\n    \"xs\": [ 1, 2 ],\n    \"o\": { \"k\": [  ] },\n    \"e\": {  }\n  }\n]\n";
        assert_eq!(format(text), expected);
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
        assert_eq!(
            formatted,
            "[\n  {\n    \"object\": { \"rows\": [\n        \". \",\n        \". \"\n      ], \"x\": 1, },\n  },\n]\n"
        );
    }

    /// Doubles print with six decimals and lose trailing zeros, integers lose `-` on zero, and
    /// string escapes stay as written.
    #[test]
    fn rewrites_numbers_and_keeps_strings() {
        assert_eq!(
            format(r#"[1.50,0.1234567,-0,2.0,"a\/b",]"#),
            "[\n  1.5,\n  0.123457,\n  0,\n  2.0,\n  \"a\\/b\"\n]\n"
        );
    }

    /// Trailing commas are added.
    #[test]
    fn adds_trailing_commas() {
        assert_eq!(format("[1,]"), "[\n  1,\n]\n");
    }

    /// Comments are allowed, even in plain .json files
    #[test]
    fn permits_comments() {
        assert!(format_bytes(b"[\n  1] // x\n]").is_ok());
    }

    /// Line length counts bytes, and a Hangul syllable is 3 bytes in UTF-8. An array of four
    /// 7-syllable strings is 102 bytes and stays on one line. An array of six is 152 bytes and wraps,
    /// although it has only 68 characters. A `\u` escape is decoded in a member name and kept
    /// in a string value. The expected text is the output of json_formatter for the same input.
    #[test]
    fn counts_cjk_text_in_bytes() {
        let row = "      \"가나다라마바사\"";
        let long_rows = vec![row; 6].join(",\n");

        let expected = [
            "[",
            "  {",
            "    \"id\": \"a\",",
            "    \"name\": { \"str\": \"한국어 이름\", },",
            "    \"가é\": \"\\uAC00\",",
            "    \"short\": [ \"가나다라마바사\", \"가나다라마바사\", \"가나다라마바사\", \"가나다라마바사\", ],",
            "    \"long\": [",
            &long_rows,
            "    ],",
            "  },",
            "]",
            "",
        ]
        .join("\n");

        let text = r#"[{{"id":"a","name":{{"str":"한국어 이름"}},"{u}AC00{u}00e9":"{u}AC00","short":[{short}],"long":[{long}]}}]"#;
        assert_eq!(format(&text), expected);
        let u = "\\u";
        let short = vec!["\"가나다라마바사\""; 4].join(",");
        let long = vec!["\"가나다라마바사\""; 6].join(",");
    }
}
