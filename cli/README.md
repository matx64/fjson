# fjson-cli

Command-line version of [fjson](https://github.com/matx64/fjson). It reads broken JSON from stdin and writes valid, formatted JSON to stdout.

## Installation

```sh
cargo install --git https://github.com/matx64/fjson fjson-cli
```

## Usage

```sh
fjson-cli < broken.json > fixed.json
```

Fix truncated JSON:

```sh
echo '{"status": "success", "items": [{"id": 1}, {"id": 2' | fjson-cli
```

Format a minified response:

```sh
curl -s https://api.example.com/data | fjson-cli
```

fjson reads one JSON value per run. For a file with one JSON value per line, run it once per line:

```sh
while IFS= read -r line; do printf '%s' "$line" | fjson-cli; done < app.log
```

## Behavior

- Broken JSON is not an error. The exit code is 0 unless reading stdin or writing stdout fails.
- Empty input prints `null`.
- Bytes that are not valid UTF-8 become `�` (U+FFFD).

The [main README](https://github.com/matx64/fjson#readme) lists what fjson fixes and its limits.
