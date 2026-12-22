# fjson

**fjson** is a JSON parser and fixer with zero dependencies. It takes _any_ input and produces valid JSON. No AI involved.

Try it at https://fjson.matx.dev.

![The fjson web page with broken JSON on the left and the repaired, formatted JSON on the right](.github/hero.png)

## What it fixes

| Problem                              | Input                    | Output                   |
| ------------------------------------ | ------------------------ | ------------------------ |
| Truncated input                      | `{"a": [1, {"b": "tex`   | `{"a": [1, {"b": "tex"}]}` |
| Missing, repeated or trailing commas | `[{"a": 1} {"b": 2},,]`  | `[{"a": 1}, {"b": 2}]`   |
| Missing colons and values            | `{"a" 1, "b": }`         | `{"a": 1, "b": null}`    |
| Single quotes, Python literals       | `{'a': True, 'b': None}` | `{"a": true, "b": null}` |
| Unquoted keys                        | `{a: 1, b: 2}`           | `{"a": 1, "b": 2}`       |
| Invalid numbers                      | `[0020, .5, 1., +3]`     | `[20, 0.5, 1.0, 3]`      |
| JSON inside strings                  | `{"a": "{\"b\": 1}"}`    | `{"a": {"b": 1}}`        |

The real output is indented with three spaces. The table shows it on one line.

## Limits

- fjson reads one JSON value. It ignores anything after that value, so newline-delimited JSON needs one call per line.
- The value must come first. fjson does not search for JSON inside other text, such as a log line that starts with a timestamp.
- String values need single or double quotes. An unquoted word becomes `true` if it starts with `t`, `false` if it starts with `f`, and `null` otherwise.
- When a key repeats, the last value wins.
- fjson replaces arrays and objects nested deeper than 256 levels with `null`.

## Use it

**Web.** Open https://fjson.matx.dev. The page runs in your browser and never uploads your JSON.

**Command line.** Install [`fjson-cli`](cli/README.md) with Cargo, then pipe JSON through it:

```sh
cargo install --git https://github.com/matx64/fjson fjson-cli
echo '{"key": "value"' | fjson-cli
```

**Rust.** Add [`fjson-core`](lib/README.md) to your project:

```sh
cargo add fjson-core
```

**JavaScript.** Build the [WebAssembly bindings](wasm/README.md) with wasm-pack.

## Development

| Directory | Contents                                     |
| --------- | -------------------------------------------- |
| `lib`     | `fjson-core`, the parser and formatter       |
| `cli`     | `fjson-cli`, which reads stdin and writes stdout |
| `wasm`    | `fjson-wasm`, the WebAssembly bindings       |
| `web`     | The web page, in plain HTML, CSS and JavaScript |

You need Rust 1.88 or newer. CI runs these checks on every pull request:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

[web/README.md](web/README.md) explains how to run and publish the page.

## Releasing

1. Set the new `version` in [Cargo.toml](Cargo.toml), run `cargo check` to update `Cargo.lock`, and merge to `main`.
2. Publish a GitHub release whose tag is that version, such as `0.2.0`.

The "CI and publish" workflow then deploys the web page and publishes `fjson-core` to crates.io. It skips the crate when that version is already there. A manual run on `main` does the same.

## License

Copyright © 2025-present, [fjson Contributors](https://github.com/matx64/fjson/graphs/contributors).

This project is [MIT](LICENSE) licensed.
