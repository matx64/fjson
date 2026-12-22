# fjson web

The page at https://matx64.github.io/fjson. It is plain HTML, CSS and JavaScript with no external requests and no build step other than the WebAssembly module.

## Running locally

Install [wasm-pack](https://github.com/wasm-bindgen/wasm-pack), then run these commands from the repository root:

```sh
wasm-pack build wasm --target web --out-dir ../web/pkg --release
python3 -m http.server 8000 -d web
```

Open http://localhost:8000. Run the `wasm-pack` command again after you change `lib` or `wasm`.

## Files

| File                 | Contents                                                  |
| -------------------- | --------------------------------------------------------- |
| `index.html`         | Markup                                                    |
| `style.css`          | Styles, with light and dark colors defined at the top     |
| `app.js`             | Loads the module and updates the output as you type       |
| `static/favicon.svg` | The logo. The PNG and ICO icons are exports of this file. |
| `pkg/`               | wasm-pack output, ignored by git                          |

## Publishing

Run the "CI and publish" workflow on `main` from the Actions tab. It tests the code, builds the module and deploys this directory to GitHub Pages. Pull requests and pushes to `main` run the same tests and build but do not deploy.
