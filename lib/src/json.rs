use std::fmt::Write;

const INDENT: &str = "   ";

pub enum Json {
    Literal(&'static str),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub const NULL: Json = Json::Literal("null");

    pub fn stringify(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, 0);
        out
    }

    fn write(&self, out: &mut String, depth: usize) {
        match self {
            Self::Literal(val) => out.push_str(val),
            Self::Number(val) => out.push_str(val),
            Self::String(val) => write_string(out, val),

            Self::Array(items) => write_block(out, depth, ['[', ']'], items, |out, item| {
                item.write(out, depth + 1);
            }),

            Self::Object(members) => {
                write_block(out, depth, ['{', '}'], members, |out, (key, val)| {
                    write_string(out, key);
                    out.push_str(": ");
                    val.write(out, depth + 1);
                })
            }
        }
    }
}

fn write_block<T>(
    out: &mut String,
    depth: usize,
    [open, close]: [char; 2],
    items: &[T],
    write_item: impl Fn(&mut String, &T),
) {
    out.push(open);

    for (i, item) in items.iter().enumerate() {
        out.push_str(if i == 0 { "\n" } else { ",\n" });
        write_indent(out, depth + 1);
        write_item(out, item);
    }

    if !items.is_empty() {
        out.push('\n');
        write_indent(out, depth);
    }

    out.push(close);
}

fn write_indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str(INDENT);
    }
}

fn write_string(out: &mut String, val: &str) {
    out.push('"');
    for c in val.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
}
