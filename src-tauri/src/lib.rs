use duplicate_cleaner_core::{
    AndroidStorageMode, AppBrandConfig, DefaultExactFileAnalyzer,
};
use std::sync::Arc;

const LINUX_ICON_PNG: &[u8] = include_bytes!("../icons/128x128.png");

const BRAND: AppBrandConfig = AppBrandConfig {
    app_name: "Duplicate File Cleaner",
    app_version: env!("CARGO_PKG_VERSION"),
    slug: "duplicate-file-cleaner",
    repo_slug: "honneground/duplicate-file-cleaner",
    update_public_key_b64: "5IQy82TUNN8dbU6061vHsEdmWQu440uZSve3c4pjclI=",
    windows_uninstall_key_name: "DuplicateFileCleaner",
    desktop_comment: "Find and safely remove exact duplicate files",
    desktop_categories: "Utility;FileTools;",
    linux_icon_png: LINUX_ICON_PNG,
    default_light_bg: "#F2F8F7",
    default_light_fg: "#161D1C",
    default_dark_bg: "#101414",
    default_dark_fg: "#DEE4E3",
    finding_phase_label: "Finding files",
    analyzing_phase_label: "Hashing files",
    android_suggested_folders: &[],
    android_storage_mode: AndroidStorageMode::Saf,
};

pub fn maybe_handle_uninstall_flag() -> bool {
    duplicate_cleaner_core::maybe_handle_uninstall_flag(&BRAND)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    duplicate_cleaner_core::run_app(
        &BRAND,
        Arc::new(DefaultExactFileAnalyzer),
        tauri::generate_context!(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use duplicate_cleaner_core::cleaner::{execute_cleanup, CleanProgress, CleanupAction};
    use duplicate_cleaner_core::scanner::{scan_folders, RootFolder, ScanOptions, ScanProgress};
    use std::{
        collections::HashSet,
        fs,
        sync::{
            atomic::{AtomicBool, AtomicUsize},
            Mutex,
        },
    };

    fn run_scan(
        roots: Vec<RootFolder>,
        options: ScanOptions,
    ) -> duplicate_cleaner_core::scanner::ScanSession {
        let cancel = AtomicBool::new(false);
        let done = AtomicUsize::new(0);
        let total = AtomicUsize::new(0);
        let phase = Mutex::new(String::new());
        let next_id = AtomicUsize::new(1);
        let progress = ScanProgress {
            cancel: &cancel,
            done: &done,
            total: &total,
            phase: &phase,
            next_id: &next_id,
            finding_label: BRAND.finding_phase_label,
            analyzing_label: BRAND.analyzing_phase_label,
        };
        scan_folders(roots, &options, &DefaultExactFileAnalyzer, &progress).unwrap()
    }

    #[test]
    fn scans_arbitrary_files_filters_categories_and_excludes_hardlinks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        fs::create_dir_all(&root).unwrap();

        let mut payload = vec![0x2Au8; 16 * 1024];
        for (i, b) in payload.iter_mut().enumerate() {
            *b = ((i * 17) % 251) as u8;
        }
        let iso_a = root.join("backup_a.iso");
        let iso_b = root.join("backup_b.iso");
        let iso_hl = root.join("backup_hl.iso");
        fs::write(&iso_a, &payload).unwrap();
        fs::write(&iso_b, &payload).unwrap();
        fs::hard_link(&iso_a, &iso_hl).unwrap();

        fs::write(root.join("photo_a.jpg"), &payload).unwrap();
        fs::write(root.join("photo_b.jpg"), &payload).unwrap();

        fs::write(root.join("tiny_a"), b"small").unwrap();
        fs::write(root.join("tiny_b"), b"small").unwrap();

        // All enabled, min_size = 0 -> tiny pair + (1 hardlink representative + iso_b + photo_a + photo_b) = 2 groups
        let full = run_scan(
            vec![RootFolder {
                path: root.clone(),
                protected: false,
            }],
            ScanOptions::default(),
        );
        assert_eq!(full.report.count, 7);
        assert_eq!(full.report.groups.len(), 2);

        // Exclude jpg while keeping Other + min_size = 1024 -> only {one of iso_a/iso_hl, iso_b}
        let filtered = run_scan(
            vec![RootFolder {
                path: root,
                protected: false,
            }],
            ScanOptions {
                extensions: Vec::new(),
                excluded_extensions: vec!["jpg".to_string()],
                min_size: 1024,
                ..ScanOptions::default()
            },
        );
        assert_eq!(filtered.report.count, 3);
        assert_eq!(filtered.report.groups.len(), 1);
        assert_eq!(filtered.report.groups[0].len(), 2);
    }

    #[test]
    fn compare_mode_protects_library_and_moves_target_to_quarantine() {
        let dir = tempfile::tempdir().unwrap();
        let lib_dir = dir.path().join("library");
        let target_dir = dir.path().join("target");
        let dest_dir = dir.path().join("quarantine");
        fs::create_dir_all(&lib_dir).unwrap();
        fs::create_dir_all(&target_dir).unwrap();
        fs::create_dir_all(&dest_dir).unwrap();

        let data = b"compare duplicate file content 2026";
        fs::write(lib_dir.join("master.bin"), data).unwrap();
        fs::write(target_dir.join("copy.bin"), data).unwrap();

        let session = run_scan(
            vec![
                RootFolder {
                    path: lib_dir.clone(),
                    protected: true,
                },
                RootFolder {
                    path: target_dir.clone(),
                    protected: false,
                },
            ],
            ScanOptions::default(),
        );
        assert_eq!(session.report.groups.len(), 1);
        let victim = session.report.groups[0]
            .iter()
            .find(|f| !f.protected)
            .unwrap();

        let cancel = AtomicBool::new(false);
        let done = AtomicUsize::new(0);
        let total = AtomicUsize::new(0);
        let phase = Mutex::new(String::new());
        let progress = CleanProgress {
            cancel: &cancel,
            done: &done,
            total: &total,
            phase: &phase,
        };
        let report = execute_cleanup(
            &session,
            HashSet::from([victim.id]),
            CleanupAction::Folder {
                path: dest_dir.clone(),
            },
            false,
            &DefaultExactFileAnalyzer,
            &progress,
        )
        .unwrap();
        assert_eq!(report.count, 1);
        assert!(lib_dir.join("master.bin").exists());
        assert!(!target_dir.join("copy.bin").exists());
        assert!(dest_dir.join("copy.bin").exists());
    }
}
