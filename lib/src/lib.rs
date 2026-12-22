#![doc = include_str!("../README.md")]

mod json;
mod parser;

use parser::Parser;

/// Parses `input` as JSON, repairs whatever is broken, and returns formatted, valid JSON.
///
/// It never fails. Input with nothing recoverable returns `null`.
///
/// String values that contain a JSON object or array are replaced by the parsed value,
/// at any level. A string that could not be parsed without dropping text stays a string.
///
/// Containers nested deeper than 256 levels are replaced by `null`.
pub fn fix(input: impl Into<String>) -> String {
    let input = input.into();
    Parser::new(&input).parse().stringify()
}

#[cfg(test)]
mod tests;
