//! Windows driver image path normalization.
//!
//! Fungsi ini hanya memproses string path.
//! Tidak memuat driver dan tidak memodifikasi konfigurasi Windows.

/// Membandingkan prefix tanpa memperhatikan kapitalisasi ASCII.
fn starts_with_ci(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .map(|part| part.eq_ignore_ascii_case(prefix))
        .unwrap_or(false)
}

/// Mengganti seluruh kemunculan token secara case-insensitive.
fn replace_ci(input: &str, token: &str, replacement: &str) -> String {
    let mut output = String::new();
    let mut remaining = input;

    loop {
        let lower = remaining.to_ascii_lowercase();
        let needle = token.to_ascii_lowercase();

        match lower.find(&needle) {
            Some(index) => {
                output.push_str(&remaining[..index]);
                output.push_str(replacement);

                remaining = &remaining[index + token.len()..];
            }

            None => {
                output.push_str(remaining);
                break;
            }
        }
    }

    output
}

/// Mengambil komponen path dari PathName.
///
/// Mendukung:
/// - path yang diapit tanda kutip
/// - path tidak dikutip yang berakhir dengan .sys
/// - path yang disertai argumen tambahan
pub fn extract_image_path(path_name: &str) -> Option<String> {
    let value = path_name.trim();

    if value.is_empty() {
        return None;
    }

    // Jika diawali tanda kutip, path berakhir pada tanda
    // kutip berikutnya.
    if let Some(quoted) = value.strip_prefix('"') {
        let end = quoted.find('"')?;

        let path = quoted[..end].trim();

        if path.is_empty() {
            return None;
        }

        return Some(path.to_string());
    }

    // Driver Windows normalnya menggunakan .sys.
    // Beberapa service dapat mempunyai file executable.
    let lower = value.to_ascii_lowercase();

    for extension in [".sys", ".exe", ".dll"] {
        if let Some(index) = lower.find(extension) {
            let end = index + extension.len();

            return Some(value[..end].trim().to_string());
        }
    }

    // Bila tidak ada extension yang dikenali, jangan
    // memotong nama path berdasarkan spasi.
    Some(value.to_string())
}

/// Mengubah bentuk path Windows ke bentuk yang lebih konsisten.
pub fn normalize_windows_path(input: &str, system_root: Option<&str>) -> Option<String> {
    let mut path = input.trim().to_string();

    if path.is_empty() {
        return None;
    }

    // Hilangkan prefix object manager yang umum.
    if starts_with_ci(&path, "\\??\\") {
        path = path[4..].to_string();
    } else if starts_with_ci(&path, "\\\\?\\") {
        path = path[4..].to_string();
    }

    if let Some(root) = system_root {
        // \SystemRoot\System32\drivers\xxx.sys
        if starts_with_ci(&path, "\\SystemRoot\\") {
            path = format!("{}\\{}", root.trim_end_matches('\\'), &path[12..]);
        }

        // %SystemRoot%\System32\drivers\xxx.sys
        path = replace_ci(&path, "%SystemRoot%", root);

        path = replace_ci(&path, "%windir%", root);
    }

    // Seragamkan separator akhir untuk keperluan
    // perbandingan path, tanpa mengubah struktur internal.
    while path.ends_with('\\') && path.len() > 3 {
        path.pop();
    }

    Some(path)
}

/// Perbandingan case-insensitive untuk path Windows.
pub fn paths_equal(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(a), Some(b)) => a.trim().eq_ignore_ascii_case(b.trim()),

        (None, None) => true,

        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_quoted_path() {
        let result = extract_image_path(r#""C:\Program Files\Demo\driver.sys" -argument"#);

        assert_eq!(result.as_deref(), Some(r"C:\Program Files\Demo\driver.sys"));
    }

    #[test]
    fn extract_unquoted_sys_path() {
        let result = extract_image_path(r"C:\Windows\System32\drivers\example.sys -flag");

        assert_eq!(
            result.as_deref(),
            Some(r"C:\Windows\System32\drivers\example.sys")
        );
    }

    #[test]
    fn expand_system_root() {
        let result = normalize_windows_path(
            r"\SystemRoot\System32\drivers\disk.sys",
            Some(r"C:\Windows"),
        );

        assert_eq!(
            result.as_deref(),
            Some(r"C:\Windows\System32\drivers\disk.sys")
        );
    }

    #[test]
    fn remove_nt_prefix() {
        let result = normalize_windows_path(r"\??\C:\Windows\System32\drivers\disk.sys", None);

        assert_eq!(
            result.as_deref(),
            Some(r"C:\Windows\System32\drivers\disk.sys")
        );
    }

    #[test]
    fn empty_path_returns_none() {
        assert_eq!(extract_image_path(" "), None);
    }

    #[test]
    fn path_comparison_ignores_case() {
        assert!(paths_equal(
            Some(r"C:\Windows\System32\drivers\Disk.sys"),
            Some(r"c:\windows\system32\drivers\disk.sys")
        ));
    }
}
