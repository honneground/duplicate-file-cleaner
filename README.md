# Duplicate File Cleaner

Find and safely remove exact byte-identical duplicate files of any type across folders. Powered by a 3-stage pipeline (file size bucketing, 4 KiB head/tail sampling, and streaming BLAKE3) with automatic hardlink exclusion so you never waste time or break shared files. Runs completely offline with zero account or background service; fingerprints are cached locally so that repeated scans are faster.

## Download

Prebuilt binaries are available on the [Releases](https://github.com/honneground/duplicate-file-cleaner/releases) page:

- **Windows** (`x64` / `arm64`: NSIS installer `*-setup.exe` and standalone portable `*-portable.exe`)
- **macOS** (Apple Silicon `.dmg` installer)
- **Linux** (`x64` / `arm64`: `.deb` installer and portable `.AppImage`)
- **Android** (`arm64` / `x64` APK, `minSdkVersion 24` — uses Android's Storage Access Framework folder picker with **zero** storage permissions)

> **macOS first launch**: Because releases are ad-hoc signed without paid Apple notarization, if macOS warns that the app cannot be verified, click **Open Anyway** in **System Settings → Privacy & Security**, or run once in Terminal:
> ```sh
> xattr -cr "/Applications/Duplicate File Cleaner.app"
> ```

### CLI install

- **Windows (PowerShell)**:
  ```powershell
  irm https://honneground.github.io/duplicate-file-cleaner/install.ps1 | iex
  ```
- **macOS (Apple Silicon) & Linux**:
  ```sh
  curl -fsSL https://honneground.github.io/duplicate-file-cleaner/install.sh | sh
  ```
  Force AppImage without root on Linux via `curl -fsSL https://honneground.github.io/duplicate-file-cleaner/install.sh | DFC_METHOD=appimage sh`.

## Web / PWA

Try or install the offline-ready Progressive Web App from [GitHub Pages](https://honneground.github.io/duplicate-file-cleaner/):

- **Desktop Chrome / Edge / Brave**: Runs 100% locally in your browser with size bucketing, 4 KiB head/tail sampling, SHA-256 verification, **Folder** quarantine moves (default safe action), and **Delete**.
- **Firefox / Safari / Mobile browsers**: Read-only preview mode with direct links to native installers.

## Features

- **3-stage exact-file pipeline**: Pre-buckets by file size (skipping `0 B` placeholders like `.gitkeep`), samples head 4 KiB + tail 4 KiB for files larger than 8 KiB, then hashes surviving candidates with streaming BLAKE3 and re-verifies every match before removal.
- **Hardlink exclusion**: Automatically identifies hardlinks pointing to the same physical file (`dev + ino` on Unix, volume serial + file index on Windows) and excludes them from duplicate groups. **Settings → Include hard links** lists them anyway; removing one frees no space.
- **Categories & minimum size filters**: Toggle `Images`, `Video`, `Audio`, `Documents`, `Archives`, and `Other` (all enabled by default, including extensionless files), plus minimum file size presets (`Any (> 0 B)`, `≥ 100 KB`, `≥ 1 MB`, `≥ 10 MB`, `≥ 100 MB`).
- **Folder modes & keep rules**: **Duplicates** and **Compare** (protect reference Libraries), multi-level tie-breaking rules, Undo, search filtering, and color-coded file-type badges.
- **Safe cleanup & verified updates**: Trash (desktop), quarantine Folder move (with collision numbering and optional empty-subfolder pruning), permanent Delete, portable self-install, and Ed25519-verified manual updates.

## Related Projects

Built on the shared [duplicate-cleaner-core](https://github.com/honneground/duplicate-cleaner-core) Rust backend and Material 3 Expressive UI shell. See also the sister app [Duplicate Image Cleaner](https://github.com/honneground/duplicate-image-cleaner) for exact pixel deduplication across image formats.

## License

Copyright (C) 2026 honneground

This project is licensed under the [GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`).
