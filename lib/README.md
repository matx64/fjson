# fjson-core

A JSON parser and fixer with zero dependencies. It takes _any_ input and produces valid JSON. No AI involved.

This is the library behind [fjson](https://github.com/matx64/fjson), which also has a [web page](https://matx64.github.io/fjson) and a command-line tool.

## Installation

```sh
cargo add fjson-core
```

## Usage

The crate has one function, `fix(input: impl Into<String>) -> String`. It returns valid JSON indented with three spaces, and it never returns an error. Input with nothing to recover returns `null`.

```rust
let broken = r#"{ "user" "foo", "age": 0020, }"#;

assert_eq!(
    fjson_core::fix(broken),
    r#"{
   "user": "foo",
   "age": 20
}"#
);
```

It closes whatever a truncated input left open:

```rust
let truncated = r#"{"id": 123, "items": [{"id": 1}, {"id": 2"#;

assert_eq!(
    fjson_core::fix(truncated),
    r#"{
   "id": 123,
   "items": [
      {
         "id": 1
      },
      {
         "id": 2
      }
   ]
}"#
);
```

## Nested JSON

`fix` replaces a string that contains a JSON object or array with the parsed value, at any level. It repairs that JSON too. If parsing the string would drop some of its text, the string stays as it is.

```rust
let nested = r#"{"payload": "{\"user\": \"alice\"}", "log": "[INFO] started"}"#;

assert_eq!(
    fjson_core::fix(nested),
    r#"{
   "payload": {
      "user": "alice"
   },
   "log": "[INFO] started"
}"#
);
```

## Limits

- `fix` reads one JSON value and ignores anything after it.
- The value must come first. `fix` does not search for JSON inside other text.
- String values need single or double quotes. An unquoted word becomes `true` if it starts with `t`, `false` if it starts with `f`, and `null` otherwise.
- When a key repeats, the last value wins.
- `fix` replaces arrays and objects nested deeper than 256 levels with `null`.

## License

Copyright © 2025-present, [fjson Contributors](https://github.com/matx64/fjson/graphs/contributors).

This project is [MIT](https://github.com/matx64/fjson/blob/main/LICENSE) licensed.
