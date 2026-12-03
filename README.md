# VerySSH

![Build](https://img.shields.io/github/actions/workflow/status/m-a-x-s-e-e-l-i-g/very-ssh/release.yml)
![License](https://img.shields.io/github/license/m-a-x-s-e-e-l-i-g/very-ssh)

VerySSH is a compact desktop launcher for the hosts in your OpenSSH config. Type an alias, select it, and connect in a terminal. The app follows the system light or dark setting.

| Dark mode | Light mode with a filtered host list |
| :---: | :---: |
| <img src="assets/veryssh-dark.png" width="330" alt="VerySSH in dark mode with six example SSH hosts"> | <img src="assets/veryssh-light.png" width="330" alt="VerySSH in light mode filtered to three staging hosts"> |

## Install

Download a build from [GitHub Releases](https://github.com/m-a-x-s-e-e-l-i-g/very-ssh/releases).

| Platform | Package | Connection requirements |
| --- | --- | --- |
| Windows x64 | Setup executable or standalone `VerySSH.exe` | Windows Terminal and OpenSSH. The standalone build also requires WebView2. |
| macOS 14.5 or later | Universal DMG for Apple Silicon and Intel | The built-in Terminal and OpenSSH. |
| Linux x64 | `.deb` for Debian and Ubuntu or `.rpm` for Fedora | OpenSSH, an up-to-date WebKitGTK 4.1 runtime, and a terminal such as Ptyxis, GNOME Terminal, Konsole, Xfce Terminal, or xterm. VerySSH uses the configured default when `xdg-terminal-exec` is available. |

Add your aliases to `~/.ssh/config` on macOS and Linux or `%USERPROFILE%\.ssh\config` on Windows.

```sshconfig
Host my-server
    HostName 192.0.2.10
    User max
```

VerySSH lists literal aliases from that file. OpenSSH handles the connection and applies your full SSH configuration, including `Include` directives, when you connect.

## Shortcuts

| Key | Action |
| --- | --- |
| Type | Filter aliases without case sensitivity |
| ↑ / ↓ | Select a host |
| Enter | Open the selected host in your terminal |
| Delete | Clear the filter |
| Esc | Close VerySSH |

You can also click a host to connect.

## Develop

Install Node.js 24 LTS, stable Rust, and the [Tauri prerequisites for your platform](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
npm run tauri dev
```

The React 19 and TypeScript frontend lives in `src/` and uses Tailwind CSS and Vite. The Tauri 2 app and Rust code live in `src-tauri/`.

```sh
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri build -- -- --locked
```

Packages are written under `src-tauri/target/release/bundle/`. On Windows, `build.bat` runs the same build command after `npm ci`. Use `build.bat onefile` for the standalone executable.

The GitHub workflow builds all three platforms on pull requests and accepts manual runs. Push a version tag such as `v2.0.0` to publish the packages using the tag's version.

## License

[MIT](LICENSE)
