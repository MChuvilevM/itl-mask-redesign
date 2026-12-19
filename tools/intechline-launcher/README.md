# Intechline Launcher

Windows x64 GUI launcher for the Intechline website.

## Build locally

Install Rust stable with the MSVC toolchain, then run from this directory:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Executable:

```
target\x86_64-pc-windows-msvc\release\intechline-launcher.exe
```

## Local demo requirements

The launcher includes an **Install dependencies** action. On Windows with Windows Package Manager (`winget`) available, it installs Git for Windows and Python 3.13 automatically. Restart the launcher after installation so Windows refreshes PATH. If `winget` is unavailable, the launcher opens official installation pages for App Installer, Git, and Python.

- Git for Windows available in PATH (includes Git Credential Manager)
- Python 3 available as `py -3` or `python`
- GitHub access to the private repository `MChuvilevM/itl-mask-redesign` (Git Credential Manager / browser sign-in)

The launcher clones the website to `%USERPROFILE%\Desktop\IntechlineDemo`, or runs `git pull --ff-only` if that folder is already a clone. It then starts a local server at `http://127.0.0.1:8080`.

The app terminates the local server process when the launcher closes.

## Build with GitHub Actions

The workflow `.github/workflows/build-intechline-launcher.yml` builds the Windows x64 executable and uploads it as the `intechline-launcher-win-x64` artifact.

## Intechline branding

The launcher uses the official logo from `assets/intechline-logo.png`. The Windows build generates a multi-resolution `.ico` file from that logo and embeds it into the executable. The GUI follows the website palette: navy `#26365b`, teal `#4b9a9a`, and pale background `#f4f7f7`.


## Typography and interface

The launcher bundles the Rubik variable typeface used on the Intechline website, so it is available offline on the target PC. Rubik is distributed under the SIL Open Font License 1.1; source: Google Fonts, `ofl/rubik`.
