pub fn find_chrome_for_testing_binary(subdir: &str, binary: &str) -> String {
    let base = std::env::var_os("CHROME_FOR_TESTING_DIR").map_or_else(
        || {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".cache/brewlog/chrome-for-testing")
        },
        std::path::PathBuf::from,
    );
    let base_path = base.join(subdir);
    let installed = base_path.join(binary);
    if installed.is_file() {
        return installed.to_string_lossy().into_owned();
    }

    // Also accept the versioned directory layout from Puppeteer.
    if let Ok(entries) = std::fs::read_dir(&base_path) {
        for entry in entries.flatten() {
            let path = entry.path().join(binary);
            if path.is_file() {
                return path.to_string_lossy().into_owned();
            }
        }
    }

    panic!(
        "Chrome for Testing binary not found at {base_path:?}. Run `workshop run -- install-e2e` to install it."
    );
}
