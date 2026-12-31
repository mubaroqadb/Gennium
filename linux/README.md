# Gennium for Linux

A light and safe web browser with the night sky in place of a start page. The window, tabs, menus, settings, and home page are drawn by the same Rust code as in the editions for macOS and Windows. Web pages are rendered by WebKitGTK, which the distributions keep up to date, so no engine comes with the browser: the package is about 3 MB.

Needs GTK 4.14 and WebKitGTK 2.50 or later, for example Ubuntu 24.04, Debian 13, or Fedora 41, on x86-64 or ARM. Works under Wayland and X11.

## Build

You need [Rust](https://rustup.rs/) and the development files of the libraries. On Debian and Ubuntu:

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev libsoup-3.0-dev libgnutls28-dev libsqlite3-dev libarchive-tools
linux/build.sh --test --deb
```

This runs the tests and writes a package for Debian and Ubuntu to `dist/linux/`, and an archive for all others, which is unpacked with `sudo tar -C /usr/local --strip-components=1 -xzf`. Without `--deb` only the archive is made. `--docker` does all of it in a container, on any system.

Gennium runs with `glib-networking` for HTTPS and `iproute2` for the carbon footprint. Videos on many websites need `gstreamer1.0-libav` and `gstreamer1.0-plugins-bad`.

## Layout

| Path | What it is |
| --- | --- |
| `win/` | The part of the Win32 API that the shared code calls, on top of GTK 4: windows, text boxes, timers, keyboard, and HTTP. The plain types are in `../win/`, shared with the edition for macOS |
| `src/main.rs` | Start, and the events of GTK on their way to the shared code |
| `src/gfx.rs` | Drawing with Cairo and Pango |
| `src/engine.rs` | WebKitGTK: pages, downloads, permissions, and the right-click menu |
| `src/dialogs.rs`, `src/find.rs`, `src/note.rs` | Dialogs, the bar for finding words, and notifications |
| `src/shell.rs` | The desktop: default browser, folders, other browsers, and the lock for the process that opens logos |
| `src/secret.rs` | Signatures of new versions, checked by GnuTLS |
| `lang.txt` | Words that only exist here |
| `Dockerfile` | The oldest system that is supported, with all that a build and a try need |

The scripts for pages, the block lists, and encrypted DNS are shared with the edition for macOS: `../src/webkit.rs`, `../mac/src/rules.rs`, and `../src/socks.rs`.

## Staying light

- WebKit keeps pages the user has left in memory, whole, and the processes of up to four sites for every gigabyte. Gennium turns both off; see `create_env` and `settings` in `src/engine.rs`. Three sites one after the other in one tab then took 1.5 GB instead of 2.3 GB.
- WebKitGTK slows down hidden pages but cannot stop them. So a sleeping tab counts as one that may be let go of: above the memory limit in the settings after three minutes, or at once through the menu of the memory meter. It comes back with its history and scroll position. A tab in which something was typed stays.
- Traffic for the carbon footprint is read with `ss`, a short look at a time.

## Staying safe

- Pages run in the sandbox of WebKitGTK. Gennium never switches it off; where it cannot start, as in a container without the rights for it, pages do not open.
- The first page waits until the block lists are ready. WebKit has to compile them once for every version of the blocker, which takes some seconds; so on the very first start a short list of the networks behind most ads and trackers comes first, and the page opens with that. See `FIRST` in `../mac/src/rules.rs`.
- Logos of websites are opened by a process of its own that may only compute and answer; the kernel refuses it everything else. In a build with `--features uji`, `printf sekat | gennium --logo` shows what it can reach.
- Certificates with a problem are refused, sites are tried with encryption first, and with encrypted DNS Gennium's own requests take the same way as the pages.

## Trying it without a screen

`docker run` with the image of `linux/build.sh --docker` needs `--cap-add=SYS_ADMIN --cap-add=NET_ADMIN --security-opt seccomp=unconfined --security-opt apparmor=unconfined --security-opt systempaths=unconfined`, or the sandbox of WebKit does not start. Run Gennium there as the user `uji`, under `Xvfb` with `openbox`, with its data in the folder that `GENNIUM_DATA` names.

## Not the same as elsewhere

- Extensions do not run yet: WebKitGTK 2.52 can read their packages, but not run them. Ads are blocked without them.
- Passwords are not imported or stored by Gennium.
- There is no small window for videos, and downloads can be canceled but not paused.
- The number of blocked ads is not shown, and the memory page has no numbers for single sites, because WebKitGTK tells neither.
- For a new version, Gennium only opens its download page.

## License

[Apache License 2.0](../LICENSE). Parts by others are listed in [THIRD-PARTY.md](../THIRD-PARTY.md).
