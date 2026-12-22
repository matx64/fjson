# fjson-wasm

WebAssembly bindings for [fjson](https://github.com/matx64/fjson). The package is not on npm, so you build it from source.

## Building

Install [wasm-pack](https://github.com/wasm-bindgen/wasm-pack), then build from the repository root:

```sh
cargo install wasm-pack --locked
wasm-pack build wasm --target web --out-dir pkg --release
```

The output goes to `wasm/pkg`. To build for the fjson web page, use `--out-dir ../web/pkg` instead.

## Usage

The module exports `fix(input: string): string`. Call `init()` once before the first call to `fix`.

```html
<script type="module">
  import init, { fix } from "./pkg/fjson_wasm.js";

  await init();

  console.log(fix('{"user" "foo", "age": 0020, }'));
</script>
```

Serve the page over HTTP. Browsers block module imports from `file://` URLs.

The [main README](https://github.com/matx64/fjson#readme) lists what fjson fixes and its limits.
