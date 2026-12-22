# fjson web

The page at https://fjson.matx.dev. It is plain HTML, CSS and JavaScript with no external requests and no build step other than the WebAssembly module.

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
| `.assetsignore`      | Files that are not deployed                               |

## Publishing

Publish a GitHub release. The "CI and publish" workflow tests the code, builds the module and deploys this directory to Cloudflare Workers as static assets. To deploy without a release, run the workflow on `main` from the Actions tab. Pull requests and pushes to `main` run the same tests and build but do not deploy.

[`wrangler.jsonc`](../wrangler.jsonc) sets the Worker name and the `fjson.matx.dev` domain. Cloudflare creates the DNS record and the certificate on the first deploy. Files listed in `.assetsignore` are not uploaded.

The workflow needs two repository secrets:

| Secret                  | Value                                                                                                        |
| ----------------------- | ------------------------------------------------------------------------------------------------------------ |
| `CLOUDFLARE_API_TOKEN`  | A token made from the "Edit Cloudflare Workers" template, limited to your account and the `matx.dev` zone     |
| `CLOUDFLARE_ACCOUNT_ID` | The account ID from the Cloudflare dashboard                                                                 |
