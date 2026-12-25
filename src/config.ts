import type { CleanerAppConfig } from "@cleaner-core/appConfig.ts";
import { AppMark } from "./AppMark.tsx";
import { ScanHeroArt } from "./ScanHeroArt.tsx";

export const FILE_CLEANER_CONFIG: CleanerAppConfig = {
  appName: "Duplicate File Cleaner",
  appVersion: "1.1.1",
  slug: "duplicate-file-cleaner",
  repoSlug: "honneground/duplicate-file-cleaner",
  storagePrefix: "duplicate-file-cleaner",
  defaultSeedColor: "#006A6A",
  defaultLightBgHex: "#F2F8F7",
  defaultDarkBgHex: "#101414",
  itemNounSingular: "file",
  itemNounPlural: "files",
  findingPhaseLabel: "Finding files",
  webMobileBannerMessage:
    "Mobile browsers cannot modify local folders. Install the native app for full cleanup.",
  webReadOnlyBannerMessage:
    "This browser only supports read-only scanning. Use Chrome/Edge or the native app to clean duplicates.",
  androidPermissionBannerMessage:
    "Grant access to a folder using Android's system folder picker.",
  androidStorageMode: "saf",
  scanModes: "exact_file_only",
  exactFileDescriptionNative:
    "Exact file · Size bucketing, 4 KB head/tail sampling, and streaming BLAKE3",
  exactFileDescriptionWeb:
    "Exact file · Size bucketing, 4 KB head/tail sampling, and SHA-256 verification",
  formatFilterMode: "categories_with_other",
  formatFilterTitle: "Categories",
  formatHelpTitle: "File categories",
  formatHelpNote:
    "All categories (including Other) are enabled by default to scan every non-empty file. Hard links to the same physical file are left out on desktop unless you include them in Settings.",
  formatGroups: [
    {
      id: "images",
      label: "Images",
      extensions: ["jpg", "jpeg", "jpe", "jfif", "png", "apng", "gif", "webp", "bmp", "tif", "tiff", "avif", "heic", "heif", "hif", "svg", "raw", "cr2", "nef", "arw", "dng"],
      description: "Photos, graphics, and camera RAW files.",
    },
    {
      id: "video",
      label: "Video",
      extensions: ["mp4", "mkv", "mov", "avi", "webm", "wmv", "flv", "m4v", "ts", "mpg", "mpeg"],
      description: "Movies, screen recordings, and video clips.",
    },
    {
      id: "audio",
      label: "Audio",
      extensions: ["mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "wma", "aiff"],
      description: "Music tracks, voice memos, and lossless audio.",
    },
    {
      id: "documents",
      label: "Documents",
      extensions: ["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "epub", "txt", "md", "csv", "rtf", "json", "xml", "html", "tex"],
      description: "Office files, PDFs, eBooks, and plain-text documents.",
    },
    {
      id: "archives",
      label: "Archives",
      extensions: ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "zst"],
      description: "Compressed archives and backup bundles.",
    },
    {
      id: "other",
      label: "Other",
      extensions: [],
      description: "Disk images, installers, binaries, code, and files without an extension.",
    },
  ],
  supportsMinSizeFilter: true,
  supportsVisualThumbnails: false,
  compareLibraryDescription:
    "Protected reference folders. Files inside a Library are never modified or removed.",
  compareTargetDescription:
    "Folders you want to clean up. Only Target files that match a Library file are shown and can be removed.",
  desktopInstallSubtitleWindows:
    "Install per-user with a Start Menu shortcut and Uninstall entry",
  desktopInstallSubtitleLinux:
    "Copy this AppImage to ~/.local/bin and add an app launcher entry",
  defaultOs: "windows",
  defaultArch: "x64",
  defaultInstallKind: "windows_portable",
  AppMark,
  HeroArt: ScanHeroArt,
};
