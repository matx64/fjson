use std::collections::HashSet;

use crate::json::Json;

const MAX_DEPTH: usize = 256;

pub struct Parser<'a> {
    rest: &'a str,
    depth: usize,
    dropped_text: bool,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            rest: input.strip_prefix('\u{feff}').unwrap_or(input),
            depth: 0,
            dropped_text: false,
        }
    }

    pub fn parse(&mut self) -> Json {
        self.parse_value()
    }

    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }

    fn eat(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        if found {
            self.next();
        }
        found
    }

    fn take_while(&mut self, matches: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(|c| !matches(c)).unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken
    }

    fn skip_whitespace(&mut self) {
        self.take_while(char::is_whitespace);
    }

    fn skip_garbage(&mut self) {
        if let Some(c) = self.next()
            && !c.is_whitespace()
            && !matches!(c, ',' | ':' | ']' | '}')
        {
            self.dropped_text = true;
        }
    }

    fn at_signed_number(&self) -> bool {
        self.rest
            .strip_prefix(['-', '+'])
            .unwrap_or(self.rest)
            .starts_with(|c: char| c.is_ascii_digit() || c == '.')
    }

    fn at_stray_quote(&self) -> bool {
        self.rest
            .strip_prefix('"')
            .is_some_and(|rest| rest.trim_start().starts_with([',', ']', '}']))
    }

    fn at_literal(&self) -> bool {
        let end = self
            .rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(self.rest.len());

        ["true", "false", "null"]
            .iter()
            .any(|literal| self.rest[..end].eq_ignore_ascii_case(literal))
    }

    fn parse_value(&mut self) -> Json {
        self.skip_whitespace();

        match self.peek() {
            Some('n' | 'N') => self.parse_literal("null"),
            Some('t' | 'T') => self.parse_literal("true"),
            Some('f' | 'F') => self.parse_literal("false"),
            Some('0'..='9' | '-' | '.') => self.parse_number(),
            Some('+') if self.at_signed_number() => self.parse_number(),
            Some('"' | '\'') => {
                let val = self.parse_string();
                self.parse_nested(val)
            }
            Some('[' | '{') if self.depth == MAX_DEPTH => {
                self.skip_container();
                Json::NULL
            }
            Some('[') => {
                self.depth += 1;
                let array = self.parse_array();
                self.depth -= 1;
                array
            }
            Some('{') => {
                self.depth += 1;
                let object = self.parse_object();
                self.depth -= 1;
                object
            }
            None | Some(',' | ':' | ']' | '}') => Json::NULL,
            Some(_) => {
                self.skip_garbage();
                Json::NULL
            }
        }
    }

    fn parse_literal(&mut self, literal: &'static str) -> Json {
        let word = self
            .take_while(|c| c.is_ascii_alphabetic())
            .to_ascii_lowercase();
        let truncated = self.rest.is_empty() && literal.starts_with(&word);

        if word != literal && !truncated {
            self.dropped_text = true;
        }
        Json::Literal(literal)
    }

    fn parse_number(&mut self) -> Json {
        let mut lex = String::new();

        if !self.eat('+') && !self.take_while(|c| c == '-').is_empty() {
            lex.push('-');
        }

        let digits = self.take_while(|c| c.is_ascii_digit());
        let integer = digits.trim_start_matches('0');
        lex.push_str(if integer.is_empty() { "0" } else { integer });

        let mut fraction = "";
        if self.eat('.') {
            fraction = self.take_while(|c| c.is_ascii_digit());
            lex.push('.');
            lex.push_str(if fraction.is_empty() { "0" } else { fraction });
        }

        if digits.is_empty() && fraction.is_empty() {
            self.dropped_text = true;
        }

        if let Some(e @ ('e' | 'E')) = self.peek() {
            self.next();
            let sign = self.peek().filter(|c| matches!(c, '-' | '+'));
            if sign.is_some() {
                self.next();
            }

            let exponent = self.take_while(|c| c.is_ascii_digit());
            if !exponent.is_empty() {
                lex.push(e);
                lex.extend(sign);
                lex.push_str(exponent);
            } else if !self.rest.is_empty() {
                self.dropped_text = true;
            }
        }

        Json::Number(lex)
    }

    fn parse_string(&mut self) -> String {
        let mut lex = String::new();
        let quote = self.next();

        while let Some(c) = self.next() {
            if Some(c) == quote {
                break;
            }

            if c != '\\' {
                lex.push(c);
                continue;
            }

            match self.next() {
                Some('b') => lex.push('\u{0008}'),
                Some('f') => lex.push('\u{000C}'),
                Some('n') => lex.push('\n'),
                Some('r') => lex.push('\r'),
                Some('t') => lex.push('\t'),
                Some('u') => match self.parse_unicode_escape() {
                    Some(c) => lex.push(c),
                    None => self.dropped_text |= !self.rest.is_empty(),
                },
                Some(c) => lex.push(c),
                None => break,
            }
        }

        lex
    }

    fn parse_unicode_escape(&mut self) -> Option<char> {
        let code = self.parse_hex4()?;

        if !(0xD800..=0xDBFF).contains(&code) {
            return char::from_u32(code);
        }

        self.rest = self.rest.strip_prefix("\\u")?;
        let low = self.parse_hex4()?;

        (0xDC00..=0xDFFF)
            .contains(&low)
            .then(|| char::from_u32(0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00)))?
    }

    fn parse_hex4(&mut self) -> Option<u32> {
        let mut code = Some(0);
        for _ in 0..4 {
            if matches!(self.peek(), None | Some('"' | '\'' | '\\')) {
                return None;
            }
            let digit = self.next()?.to_digit(16);
            code = code.zip(digit).map(|(code, digit)| code * 16 + digit);
        }
        code
    }

    fn parse_nested(&self, val: String) -> Json {
        let trimmed = val.trim();

        if trimmed.len() > 1 && trimmed.starts_with(['{', '[']) && self.depth < MAX_DEPTH {
            let mut nested = Parser {
                depth: self.depth,
                ..Parser::new(trimmed)
            };
            let json = nested.parse();
            while !nested.rest.is_empty() {
                nested.skip_garbage();
            }

            if !nested.dropped_text {
                return json;
            }
        }

        Json::String(val)
    }

    fn parse_array(&mut self) -> Json {
        let mut items = Vec::new();
        self.next();

        loop {
            self.skip_whitespace();

            match self.peek() {
                None => break,
                Some(']') => {
                    self.next();
                    break;
                }
                Some(',') => {
                    self.next();
                }
                Some(c) => {
                    items.push(self.parse_value());
                    self.skip_to_next_item(c == '\'');
                }
            }
        }

        Json::Array(items)
    }

    fn skip_to_next_item(&mut self, single_quoted: bool) {
        let has_gap = self.rest.starts_with(char::is_whitespace);
        self.skip_whitespace();

        let missing_comma = match self.peek() {
            Some('[' | '{') => true,
            Some('"') => has_gap && !self.at_stray_quote(),
            Some('\'') => has_gap && single_quoted,
            _ => has_gap && (self.at_signed_number() || self.at_literal()),
        };

        if !missing_comma {
            while !matches!(self.peek(), None | Some(']' | ',')) {
                self.skip_garbage();
            }
        }
    }

    fn parse_object(&mut self) -> Json {
        let mut members = Vec::new();
        let mut after_comma = true;
        let mut after_gap = false;
        let mut after_single_quoted = false;
        self.next();

        loop {
            self.skip_whitespace();

            let Some(c) = self.peek() else { break };
            let unread = self.rest.len();
            let key = match c {
                '}' => {
                    self.next();
                    break;
                }
                '"' if after_comma || !self.at_stray_quote() => Some(self.parse_string()),
                '\'' if after_comma || (after_gap && after_single_quoted) => {
                    Some(self.parse_string())
                }
                _ if after_comma || after_gap => self.parse_unquoted_key(),
                _ => None,
            };

            if let Some(key) = key {
                self.take_while(|c| c == ':' || c.is_whitespace());
                members.push((key, self.parse_value()));
                after_comma = false;
                after_gap = self.rest.starts_with(char::is_whitespace);
                after_single_quoted = c == '\'';
            } else {
                after_comma = c == ',';
                after_gap = false;
                if self.rest.len() == unread {
                    self.skip_garbage();
                }
            }
        }

        Json::Object(keep_last_duplicates(members))
    }

    fn parse_unquoted_key(&mut self) -> Option<String> {
        let word = self.take_while(|c| {
            !c.is_whitespace() && !matches!(c, ':' | ',' | '"' | '\'' | '{' | '}' | '[' | ']')
        });
        if word.is_empty() {
            return None;
        }

        self.skip_whitespace();
        if self.peek() == Some(':') {
            return Some(word.to_string());
        }

        self.dropped_text = true;
        None
    }

    fn skip_container(&mut self) {
        let mut open = 0;
        self.dropped_text = true;

        while let Some(c) = self.peek() {
            if c == '"' {
                self.parse_string();
                continue;
            }

            self.next();
            match c {
                '[' | '{' => open += 1,
                ']' | '}' => open -= 1,
                _ => {}
            }
            if open == 0 {
                break;
            }
        }
    }
}

fn keep_last_duplicates(mut members: Vec<(String, Json)>) -> Vec<(String, Json)> {
    let mut seen = HashSet::new();
    let keep: Vec<bool> = members
        .iter()
        .rev()
        .map(|(key, _)| seen.insert(key.as_str()))
        .collect();

    let mut keep = keep.into_iter().rev();
    members.retain(|_| keep.next().unwrap_or(true));
    members
}
