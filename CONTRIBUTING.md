# Contributing to Gennium

Thanks for wanting to help. Bug fixes, features, translations, and documentation are all welcome. Gennium is licensed under the [Apache License 2.0](LICENSE). Contributors also agree to the [Contributor License Agreement](CLA.md) (CLA).

## Before you start

For anything larger than a small fix, open an issue first so we can agree on the approach before you spend time on it.

## Making a change

1. Fork this repository and create a branch for your change.
2. Build and test. The tests must pass.

   On macOS, with [Rust](https://rustup.rs/) and the Xcode command line tools:
   ```sh
   mac/build.sh --test
   ```
   On 64-bit Windows, with the MSVC toolchain of Rust:
   ```powershell
   .\build.ps1 -Test
   ```
   On Linux, with the packages named in [its own page](linux/README.md):
   ```sh
   linux/build.sh --test
   ```
   The workflow [Check](.github/workflows/check.yml) runs the same tests on all systems for every pull request. It also turns down what [Clippy](https://doc.rust-lang.org/clippy/) warns about; to see that beforehand, run `cargo clippy --workspace --all-targets` in the folder of the edition, or in the root for Windows.
   A change in `src/` affects all editions. With [mingw-w64](https://www.mingw-w64.org/), a Mac can check the Windows browser too: `cargo check --target x86_64-pc-windows-gnu -p gennium`. The edition for Linux builds anywhere with Docker: `linux/build.sh --docker --test`.
3. Keep the change focused, and match the style of the surrounding code.
4. Open a pull request that says what changed and why.
5. In your first pull request, agree to the [CLA](CLA.md) with this comment: `I have read the Gennium CLA, version 1.0, and I agree to it.` You keep the copyright to your work.
6. The maintainer reviews it. `main` only takes pull requests that the maintainer has approved, and a commit added after that needs a new approval.

## Project layout

| Path | What it is |
| --- | --- |
| `src/` | The browser, shared by all editions: window, tabs, drawing, settings, start page, and extensions |
| `src/look.rs` | Name, colors, and page addresses |
| `src/mcp.rs`, `src/agent.rs`, `assets/agent.js` | AI agents such as Claude Code: the server that `Gennium --mcp` starts, what the user is asked, and what happens on a page |
| `src/mister.rs` | Hands downloads to Mister Download Manager |
| `src/rail.rs`, `src/finder.rs` | The tabs at the side with their memory, and the box of a new tab with its landscape |
| `src/scene.rs`, `src/sky.rs`, `src/mark.rs`, `src/glyph.rs` | The wallpapers, the shapes of the logo, the comet, and the leaf, and the icons |
| `src/engine.rs` | WebView2 |
| `src/webkit.rs`, `src/socks.rs` | Scripts for pages in WebKit, and the proxy for encrypted DNS, both on macOS and Linux |
| `src/climb.rs`, `src/doh.rs` | HTTPS first, and encrypted DNS |
| `src/icon.rs`, `src/logo.rs` | Logos of websites, and the locked process that opens them |
| `src/carbon.rs` | The carbon footprint: the model, and the totals per day |
| `src/jar.rs` | Containers: tabs with cookies and logins of their own |
| `src/crx.rs`, `src/ext.rs` | Extensions of the Chrome Web Store |
| `src/shop.rs`, `src/shop_page.rs`, `extensions/` | The [store](docs/extension-store.md): its catalog, its page, and one file for every extension in it |
| `src/passwords.rs` | Import of passwords from a CSV file, on Windows |
| `src/translate.rs` | Translator for pages and selected text, contributed by [PhamTriHien](https://github.com/PhamTriHien) |
| `src/picks.rs` | Picking many bookmarks, to delete or move them at once |
| `src/moving.rs` | Export and import of bookmarks, history, and settings, for moving to another computer |
| `src/web.rs` | The requests Gennium itself sends |
| `src/update.rs`, `src/renew.rs` | New versions: finding and checking them, and how a portable Gennium on Windows puts one in its own place |
| `src/blocker.rs`, `src/zip.rs` | The ad blocker with its lists, and the reader of ZIP packages for them and for extensions |
| `mac/` | The macOS edition: WebKit, AppKit, and the comparison with other browsers; see [its own page](mac/README.md) |
| `linux/` | The Linux edition: WebKitGTK and GTK 4; see [its own page](linux/README.md) |
| `win/` | Types and numbers of Windows that the shared code uses, for the systems that do not have them |
| `setup/` | The installer and uninstaller for Windows, and the installers in one line for all systems: `install.sh` and `install.ps1`, which every build tries with `try.sh` |
| `assets/` | Icons (made by `tools/icons.py`; those of the interface are lines in `icons.txt`), the ad blocker, and the texts of the interface |
| `store/` | Packaging for the Microsoft Store |
| `site/` | The look of [the website](https://mubaroqadb.github.io/Gennium/); `tools/site.py` makes its pages from the README files, and `tools/land.py` its landscape |
| `docs/` | The README in other languages with its pictures, and designs for larger changes, such as [the extension store](docs/extension-store.md) |

## Extensions in the store

An entry is one file in `extensions/`, named after the id of the extension; the fields are explained in [the design](docs/extension-store.md#the-catalog). So far only extensions of the Chrome Web Store can be entered. Install the extension in Gennium and use it, then let the tool note the version, its SHA-256, its permissions, and how it did:

```sh
python3 tools/shop.py tried ID macos=yes
python3 tools/shop.py check
```

`mac/bench/ekstensi.py ID` shows whether its background and its window run on a Mac. The maintainer signs the catalog.

A harmful extension is reported with a file in `extensions/bad/`, also named after its id. Gennium switches it off for everyone who has it, wherever it came from, so the report has to show what it does:

```json
{
  "name": "Name of the extension",
  "why": { "en": "Sends the passwords you type to somebody else" },
  "source": "https://example.com/the-report"
}
```

## Translations

The texts of the interface are in `assets/lang.txt`, and those that only exist on macOS or Linux in `mac/lang.txt` and `linux/lang.txt`. Every text is one line with 23 columns; the first line of the file names them. The first column is Indonesian and the key used in the code. Keep the number and the order of the `{}` placeholders the same in all columns; the tests check their number. The Russian texts were first contributed by [Voinorovskii](https://github.com/Voinorovskii).

The README is in `docs/i18n/`, one file per language. The website takes its texts from there, by the place of each part, so keep the parts in the same order; the few words that only the website has are in `WORDS` in `tools/site.py`.

## Releases

Renew the lists of the ad blocker first: `python3 tools/filters.py easylist.txt easyprivacy.txt assets/blocker.zip`, with both files from [easylist.to](https://easylist.to/). On macOS uBlock Origin Lite leaves these two lists to Gennium.

A release only has files that the workflow [Build](.github/workflows/build.yml) made and attested, for every system, so that everybody can check which source code a download comes from. The only others are the signatures described below; nothing that was built on a computer of our own goes in.

For Windows, the same source gives the same `Gennium.exe` and `Gennium-Setup.exe`, to the last byte: run `.\build.ps1` on the commit of a release with the version of Rust in [build.yml](.github/workflows/build.yml), and compare. The installers hold that same `Gennium.exe`; only the number that Windows Installer wants for every new package differs.

Make a new catalog of the store as well, with `python3 tools/shop.py build`: it is valid for 90 days, and the one in `assets/shop/` comes with Gennium. `publish` brings it to those who have an older version.

Gennium only offers a new version when its file is signed. `tools/sign.sh VERSION FILE` makes `FILE.sig` for `Gennium.msi`, `Gennium-32bit.msi`, `Gennium-Portable.zip`, `Gennium-Portable-32bit.zip`, `Gennium-Setup.exe`, `Gennium.dmg`, `Gennium.deb`, `Gennium-arm64.deb`, and the two archives for Linux; the signatures are uploaded with the release, and the installers in one line check them as well. It refuses a file without the attestation of that workflow, so sign what was downloaded from GitHub. The key is in the Keychain of the one who publishes and nowhere else, `KEY` in `src/update.rs` is its public half.

The new version number goes into `main` with a pull request too: four `Cargo.toml` and three `Cargo.lock` files. Once it is approved, the tag `v` with that number is set on its last commit and starts the workflow. The pull request is merged when the release is out, so that the links in the README never lead to files that are not there yet.

## Security

Please do not open a public issue for a security problem. Report it privately to the owner of the project instead.
