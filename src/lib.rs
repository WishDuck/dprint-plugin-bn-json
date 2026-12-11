#[cfg(feature = "wasm")]
mod wasm_plugin;

/// The longest one-line array or object, in bytes, counting the separator before it.
const MAX_LINE: usize = 90;

struct Node<'a> {
    leading: Vec<&'a [u8]>,
    value: Value<'a>,
}

struct Entry<'a, T> {
    item: T,
    after: Vec<&'a [u8]>,
}

struct Member<'a> {
    leading: Vec<&'a [u8]>,
    name: Vec<u8>,
    before_colon: Vec<&'a [u8]>,
    value: Node<'a>,
}

enum Value<'a> {
    Object(Vec<Entry<'a, Member<'a>>>, Vec<&'a [u8]>),
    Array(Vec<Entry<'a, Node<'a>>>, Vec<&'a [u8]>),
    /// A string token with its quotes and escapes, as written.
    String(&'a [u8]),
    /// A number already written in the output form.
    Number(Vec<u8>),
    /// `true`, `false` or `null`.
    Literal(&'a [u8]),
}

/// Formats a `.jsonc` file with dprint-plugin-json, and any other file like json_formatter.
/// Returns `None` when the file is already formatted.
pub fn format_file(bytes: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let formatted = format_bytes(bytes)?;
    Ok((formatted != bytes).then_some(formatted))
}

/// Returns `text` formatted, or an error with the line and column of the first syntax error.
pub fn format_bytes(text: &[u8]) -> Result<Vec<u8>, String> {
    let mut parser = Parser { text, pos: 0 };
    std::str::from_utf8(text).map_err(|e| {
        parser.pos = e.valid_up_to();
        parser.error("invalid UTF-8")
    })?;
    let root = parser.value()?;
    let trailing = parser.trivia()?;
    if parser.pos != text.len() {
        return Err(parser.error("expected the end of the file"));
    }
    let mut formatter = Formatter {
        out: Vec::with_capacity(text.len()),
        indent: 0,
        depth: -1,
        need_separator: false,
        need_wrap: Vec::new(),
    };
    formatter.comments(&root.leading);
    formatter.format(&root.value, false);
    formatter.need_separator = false; // A document has no comma after its root value.
    formatter.out.push(b'\n');
    formatter.comments(&trailing);
    Ok(formatter.out)
}

struct Parser<'a> {
    text: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn error(&self, message: &str) -> String {
        let before = &self.text[..self.pos.min(self.text.len())];
        let line_start = before
            .iter()
            .rposition(|&c| c == b'\n')
            .map_or(0, |i| i + 1);
        let line = before.iter().filter(|&&c| c == b'\n').count() + 1;
        format!("{line}:{}: {message}", before.len() - line_start + 1)
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    fn comment(&mut self) -> Result<&'a [u8], String> {
        let start = self.pos;
        self.pos += 1;
        match self.peek() {
            Some(b'/') => {
                self.pos += 1;
                while !matches!(self.peek(), None | Some(b'\n' | b'\r')) {
                    self.pos += 1;
                }
            }
            Some(b'*') => {
                self.pos += 1;
                loop {
                    if self.pos + 1 >= self.text.len() {
                        return Err(self.error("unterminated block comment"));
                    }
                    if &self.text[self.pos..self.pos + 2] == b"*/" {
                        self.pos += 2;
                        break;
                    }
                    self.pos += 1;
                }
            }
            _ => return Err(self.error("invalid comment type in file")),
        }
        Ok(&self.text[start..self.pos])
    }

    /// Skips whitespace, retaining comments for the formatter.
    fn trivia(&mut self) -> Result<Vec<&'a [u8]>, String> {
        let mut comments = Vec::new();
        loop {
            match self.peek() {
                Some(b' ' | b'\n' | b'\t' | b'\r') => self.pos += 1,
                Some(b'/') => comments.push(self.comment()?),
                _ => return Ok(comments),
            }
        }
    }

    /// Consumes `close` or a comma; comments before the delimiter stay with the last item.
    fn separator(&mut self, close: u8) -> Result<(bool, Vec<&'a [u8]>), String> {
        let after = self.trivia()?;
        match self.peek() {
            Some(b',') => {
                self.pos += 1;
                Ok((false, after))
            }
            Some(c) if c == close => {
                self.pos += 1;
                Ok((true, after))
            }
            _ => Err(self.error(&format!("expected ',' or '{}'", close as char))),
        }
    }

    fn value(&mut self) -> Result<Node<'a>, String> {
        let leading = self.trivia()?;
        let value = match self.peek() {
            Some(b'{') => self.object()?,
            Some(b'[') => self.array()?,
            Some(b'"') => Value::String(self.string()?),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.pos;
                while matches!(
                    self.peek(),
                    Some(b'+' | b'-' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.pos += 1;
                }
                Value::Number(
                    format_number(&self.text[start..self.pos])
                        .ok_or_else(|| self.error("invalid number"))?,
                )
            }
            _ => {
                let rest = &self.text[self.pos..];
                let literal = [&b"true"[..], b"false", b"null"]
                    .into_iter()
                    .find(|word| rest.starts_with(word))
                    .ok_or_else(|| self.error("expected a value"))?;
                self.pos += literal.len();
                Value::Literal(literal)
            }
        };
        Ok(Node { leading, value })
    }

    fn array(&mut self) -> Result<Value<'a>, String> {
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            let leading = self.trivia()?;
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Value::Array(items, leading));
            }
            let mut item = self.value()?;
            item.leading = leading;
            let (end, after) = self.separator(b']')?;
            items.push(Entry { item, after });
            if end {
                return Ok(Value::Array(items, Vec::new()));
            }
        }
    }

    fn object(&mut self) -> Result<Value<'a>, String> {
        self.pos += 1;
        let mut members = Vec::new();
        loop {
            let leading = self.trivia()?;
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(Value::Object(members, leading));
            }
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a member name"));
            }
            let name = unescape(self.string()?);
            let before_colon = self.trivia()?;
            if self.peek() != Some(b':') {
                return Err(self.error("expected ':'"));
            }
            self.pos += 1;
            let value = self.value()?;
            let (end, after) = self.separator(b'}')?;
            members.push(Entry {
                item: Member {
                    leading,
                    name,
                    before_colon,
                    value,
                },
                after,
            });
            if end {
                return Ok(Value::Object(members, Vec::new()));
            }
        }
    }

    /// Returns the string token at the cursor, with its quotes.
    fn string(&mut self) -> Result<&'a [u8], String> {
        let start = self.pos;
        self.pos += 1;
        loop {
            match self.peek() {
                Some(b'"') => break,
                Some(b'\\') => self.pos += 2,
                Some(c) if c >= 0x20 => self.pos += 1,
                _ => return Err(self.error("unterminated string")),
            }
        }
        self.pos += 1;
        Ok(&self.text[start..self.pos])
    }
}

/// Decodes the escapes of a string token, without its quotes, like `JsonIn::get_string`.
fn unescape(token: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(token.len());
    let mut bytes = token[1..token.len() - 1].iter().copied();
    while let Some(c) = bytes.next() {
        if c != b'\\' {
            out.push(c);
            continue;
        }
        match bytes.next() {
            Some(b'b') => out.push(0x08),
            Some(b'f') => out.push(0x0c),
            Some(b'n') => out.push(b'\n'),
            Some(b'r') => out.push(b'\r'),
            Some(b't') => out.push(b'\t'),
            Some(b'u') => {
                let hex: Vec<u8> = bytes.by_ref().take(4).collect();
                let code = std::str::from_utf8(&hex)
                    .ok()
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok());
                let c = code
                    .and_then(char::from_u32)
                    .unwrap_or(char::REPLACEMENT_CHARACTER);
                out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
            Some(c) => out.push(c),
            None => {}
        }
    }
    out
}

/// Writes a number like `format()` in `tools/format/format.cpp`.
///
/// A number without `.` is an integer, scaled by its exponent like `JsonIn::get_any_int`.
/// A number with `.` is a double, printed with `std::to_string` and stripped of trailing zeros.
fn format_number(raw: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(raw).ok()?;
    let (negative, unsigned) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
        None => (unsigned, 0),
    };
    let (int_digits, fract_digits) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if int_digits.is_empty()
        || !int_digits
            .bytes()
            .chain(fract_digits.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let integral = int_digits.parse::<u64>().ok()?;
    if !mantissa.contains('.') {
        // get_any_int multiplies by 10 twice for each step of a positive exponent.
        let scaled = match exponent {
            ..0 => {
                integral
                    / 10u64
                        .checked_pow(exponent.unsigned_abs())
                        .unwrap_or(u64::MAX)
            }
            _ => integral.checked_mul(100u64.checked_pow(exponent as u32)?)?,
        };
        let sign = if negative && scaled != 0 { "-" } else { "" };
        return Some(format!("{sign}{scaled}").into_bytes());
    }
    let fract = if fract_digits.is_empty() {
        0
    } else {
        fract_digits.parse::<u64>().ok()?
    };
    let fract_exp = exponent - fract_digits.len() as i32;
    let sum = fract as f64 * 10f64.powi(fract_exp) + integral as f64 * 10f64.powi(exponent);
    let mut out = format!("{:.6}", if negative { -sum } else { sum });
    out.truncate(out.trim_end_matches('0').len());
    if out.ends_with('.') {
        out.push('0');
    }
    Some(out.into_bytes())
}

/// The output state of `JsonOut` with pretty printing on.
struct Formatter {
    out: Vec<u8>,
    indent: usize,
    depth: i32,
    need_separator: bool,
    need_wrap: Vec<bool>,
}

impl Formatter {
    /// True when `indent` is below `level`, or when the innermost array or object wraps.
    fn wraps_at(&self, level: usize) -> bool {
        self.indent < level || self.need_wrap.last() == Some(&true)
    }

    fn break_or_space(&mut self, level: usize) {
        if self.wraps_at(level) {
            self.out.push(b'\n');
            self.out.resize(self.out.len() + self.indent * 2, b' ');
        } else {
            self.out.push(b' ');
        }
    }

    fn write_separator(&mut self) {
        if self.need_separator {
            self.out.push(b',');
            self.break_or_space(2);
            self.need_separator = false;
        } else if self.out.ends_with(b"\n") {
            self.out.resize(self.out.len() + self.indent * 2, b' ');
        }
    }

    fn start(&mut self, open: u8, wrap: bool) {
        self.write_separator();
        self.out.push(open);
        self.need_wrap.push(wrap);
        self.indent += 1;
        self.break_or_space(2);
    }

    fn end(&mut self, close: u8, has_items: bool) {
        self.indent -= 1;
        if has_items {
            self.out.push(b',');
        }
        if self.out.ends_with(b"\n") {
            self.out.resize(self.out.len() + self.indent * 2, b' ');
        } else {
            self.break_or_space(1);
        }
        self.need_wrap.pop();
        self.out.push(close);
        self.need_separator = true;
    }

    fn scalar(&mut self, text: &[u8]) {
        self.write_separator();
        self.out.extend_from_slice(text);
        self.need_separator = true;
    }

    /// Comments force the containing collection to wrap; each occupies its own line.
    fn comments(&mut self, comments: &[&[u8]]) {
        if !comments.is_empty() && self.out.ends_with(b" ") {
            while self.out.last() == Some(&b' ') {
                self.out.pop();
            }
        }
        for &text in comments {
            if self.need_separator {
                self.out.push(b',');
                self.need_separator = false;
            }
            if !self.out.is_empty() && !self.out.ends_with(b"\n") {
                self.out.push(b'\n');
            }
            self.out.resize(self.out.len() + self.indent * 2, b' ');
            self.out.extend_from_slice(text);
            self.out.push(b'\n');
        }
    }

    /// Writes a member name like `JsonOut::member`.
    fn member(&mut self, name: &[u8]) {
        self.write_separator();
        self.out.push(b'"');
        for &c in name {
            match c {
                b'"' => self.out.extend_from_slice(b"\\\""),
                b'\\' => self.out.extend_from_slice(b"\\\\"),
                0x08 => self.out.extend_from_slice(b"\\b"),
                0x0c => self.out.extend_from_slice(b"\\f"),
                b'\n' => self.out.extend_from_slice(b"\\n"),
                b'\r' => self.out.extend_from_slice(b"\\r"),
                b'\t' => self.out.extend_from_slice(b"\\t"),
                ..0x20 => self.out.extend_from_slice(format!("\\u{c:04X}").as_bytes()),
                _ => self.out.push(c),
            }
        }
        self.out.extend_from_slice(b"\": ");
    }

    fn format(&mut self, value: &Value, force_wrap: bool) {
        self.depth += 1;
        match value {
            Value::Object(..) | Value::Array(..) => self.collection(value, force_wrap),
            Value::String(text) | Value::Literal(text) => self.scalar(text),
            Value::Number(text) => self.scalar(text),
        }
        self.depth -= 1;
    }

    fn has_comments(value: &Value) -> bool {
        match value {
            Value::Array(items, trailing) => {
                !trailing.is_empty()
                    || items.iter().any(|entry| {
                        !entry.item.leading.is_empty()
                            || !entry.after.is_empty()
                            || Self::has_comments(&entry.item.value)
                    })
            }
            Value::Object(members, trailing) => {
                !trailing.is_empty()
                    || members.iter().any(|entry| {
                        let m = &entry.item;
                        !m.leading.is_empty()
                            || !m.before_colon.is_empty()
                            || !m.value.leading.is_empty()
                            || !entry.after.is_empty()
                            || Self::has_comments(&m.value.value)
                    })
            }
            _ => false,
        }
    }

    /// Writes an array or object on one line, and again wrapped when that line is too long.
    fn collection(&mut self, value: &Value, force_wrap: bool) {
        if self.depth > 1 && !force_wrap && !Self::has_comments(value) {
            let start = self.out.len();
            let need_separator = self.need_separator;
            self.write_collection(value, false);
            if self.out.len() - start <= MAX_LINE {
                return;
            }
            self.out.truncate(start);
            self.need_separator = need_separator;
        }
        self.write_collection(value, true);
    }

    fn write_collection(&mut self, value: &Value, wrap: bool) {
        match value {
            Value::Array(items, trailing) => {
                self.start(b'[', wrap);
                for entry in items {
                    self.comments(&entry.item.leading);
                    self.format(&entry.item.value, false);
                    self.comments(&entry.after);
                }
                self.comments(trailing);
                self.end(
                    b']',
                    wrap && trailing.is_empty() && items.last().is_some_and(|e| e.after.is_empty()),
                );
            }
            Value::Object(members, trailing) => {
                self.start(b'{', wrap);
                for entry in members {
                    let m = &entry.item;
                    self.comments(&m.leading);
                    self.member(&m.name);
                    if !m.before_colon.is_empty() {
                        self.out.truncate(self.out.len() - 2); // Remove ": " for comments before the colon.
                        self.need_separator = false;
                        self.comments(&m.before_colon);
                        self.out.resize(self.out.len() + self.indent * 2, b' ');
                        self.out.extend_from_slice(b": ");
                    }
                    if !m.value.leading.is_empty() {
                        self.comments(&m.value.leading);
                        self.out.resize(self.out.len() + self.indent * 2, b' ');
                    }
                    let grid = matches!(&m.name[..], b"rows" | b"blueprint")
                        && matches!(&m.value.value, Value::Array(rows, _) if rows.len() > 1);
                    self.format(&m.value.value, grid);
                    self.comments(&entry.after);
                }
                self.comments(trailing);
                self.end(
                    b'}',
                    wrap && trailing.is_empty()
                        && members.last().is_some_and(|e| e.after.is_empty()),
                );
            }
            _ => unreachable!("write_collection takes an array or an object"),
        }
    }
}
