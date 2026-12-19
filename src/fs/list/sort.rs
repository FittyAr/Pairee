use crate::fs::entry::FileEntry;

fn cmp_natural(a: &str, b: &str, case_sensitive: bool) -> std::cmp::Ordering {
    let mut a_chars = a.chars().peekable();
    let mut b_chars = b.chars().peekable();

    loop {
        match (a_chars.peek(), b_chars.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(&ca), Some(&cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let mut num_a: u64 = 0;
                    while let Some(&c) = a_chars.peek() {
                        if c.is_ascii_digit() {
                            num_a = num_a
                                .saturating_mul(10)
                                .saturating_add(c.to_digit(10).unwrap() as u64);
                            a_chars.next();
                        } else {
                            break;
                        }
                    }
                    let mut num_b: u64 = 0;
                    while let Some(&c) = b_chars.peek() {
                        if c.is_ascii_digit() {
                            num_b = num_b
                                .saturating_mul(10)
                                .saturating_add(c.to_digit(10).unwrap() as u64);
                            b_chars.next();
                        } else {
                            break;
                        }
                    }
                    match num_a.cmp(&num_b) {
                        std::cmp::Ordering::Equal => continue,
                        ord => return ord,
                    }
                } else {
                    let mut char_a = a_chars.next().unwrap();
                    let mut char_b = b_chars.next().unwrap();
                    if !case_sensitive {
                        char_a = char_a.to_lowercase().next().unwrap_or(char_a);
                        char_b = char_b.to_lowercase().next().unwrap_or(char_b);
                    }
                    match char_a.cmp(&char_b) {
                        std::cmp::Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
            }
        }
    }
}

fn cmp_standard(a: &str, b: &str, case_sensitive: bool) -> std::cmp::Ordering {
    if case_sensitive {
        a.cmp(b)
    } else {
        a.to_lowercase().cmp(&b.to_lowercase())
    }
}

/// Name order of the panels: digit runs compare as numbers when `natural`
/// ("treat digits as numbers"), letter case is ignored unless
/// `case_sensitive`. Lists outside the panels (search results, folder
/// comparisons) use it so they read in the same order.
pub fn compare_names(a: &str, b: &str, natural: bool, case_sensitive: bool) -> std::cmp::Ordering {
    if natural {
        cmp_natural(a, b, case_sensitive)
    } else {
        cmp_standard(a, b, case_sensitive)
    }
}

fn entry_sort_key_ext(entry: &FileEntry, sort_folder_names_by_extension: bool) -> String {
    if entry.is_dir && !sort_folder_names_by_extension {
        String::new()
    } else {
        std::path::Path::new(&entry.name)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    }
}

/// The key a listing is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    #[default]
    Name,
    Extension,
    Size,
    /// Last write time.
    Date,
    Unsorted,
    /// Creation time.
    Created,
    /// Last access time.
    Accessed,
    /// Owner name ([`SortField::needs_owner`]).
    Owner,
    /// `descript.ion` description ([`SortField::needs_description`]).
    Description,
}

impl SortField {
    pub const ALL: [Self; 9] = [
        Self::Name,
        Self::Extension,
        Self::Size,
        Self::Date,
        Self::Unsorted,
        Self::Created,
        Self::Accessed,
        Self::Owner,
        Self::Description,
    ];

    /// The listing must fill in `FileEntry::owner` to sort by this.
    pub fn needs_owner(self) -> bool {
        self == Self::Owner
    }

    /// The listing must fill in `FileEntry::description` to sort by this.
    pub fn needs_description(self) -> bool {
        self == Self::Description
    }
}

/// Seconds since the epoch, for comparing times (unknown first).
fn time_key(time: Option<std::time::SystemTime>) -> Option<u64> {
    time.map(|t| {
        t.duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    })
}

pub fn sort_entries(
    entries: &mut Vec<FileEntry>,
    sort_field: SortField,
    sort_reverse: bool,
    case_sensitive_sort: bool,
    treat_digits_as_numbers: bool,
    sort_folder_names_by_extension: bool,
) {
    if matches!(sort_field, SortField::Unsorted) {
        // No sorting — just pin ".." first
        if let Some(pos) = entries.iter().position(|e| e.name == "..") {
            let dotdot = entries.remove(pos);
            entries.insert(0, dotdot);
        }
    } else {
        entries.sort_by(|a, b| {
            // ".." is always first
            if a.name == ".." {
                return std::cmp::Ordering::Less;
            }
            if b.name == ".." {
                return std::cmp::Ordering::Greater;
            }

            // Directories sort before files in every mode, also in reverse
            // order (as in Far, reversing only orders the folders and the
            // files among themselves). By extension, "Sort folder names by
            // extension" only decides how the folders sort among themselves.
            let dir_order = match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            };

            if dir_order != std::cmp::Ordering::Equal {
                return dir_order;
            }

            let by_name = || {
                if treat_digits_as_numbers {
                    cmp_natural(&a.name, &b.name, case_sensitive_sort)
                } else {
                    cmp_standard(&a.name, &b.name, case_sensitive_sort)
                }
            };
            let by_text = |x: &Option<String>, y: &Option<String>| {
                let (x, y) = (x.as_deref().unwrap_or(""), y.as_deref().unwrap_or(""));
                cmp_standard(x, y, case_sensitive_sort).then_with(by_name)
            };
            let name_ord = match sort_field {
                SortField::Name => by_name(),
                SortField::Extension => {
                    let ext_a = entry_sort_key_ext(a, sort_folder_names_by_extension);
                    let ext_b = entry_sort_key_ext(b, sort_folder_names_by_extension);
                    let ext_ord = if treat_digits_as_numbers {
                        cmp_natural(&ext_a, &ext_b, case_sensitive_sort)
                    } else {
                        cmp_standard(&ext_a, &ext_b, case_sensitive_sort)
                    };
                    if ext_ord == std::cmp::Ordering::Equal {
                        // Secondary sort by name when extensions are equal
                        if treat_digits_as_numbers {
                            cmp_natural(&a.name, &b.name, case_sensitive_sort)
                        } else {
                            cmp_standard(&a.name, &b.name, case_sensitive_sort)
                        }
                    } else {
                        ext_ord
                    }
                }
                SortField::Size => {
                    // Dirs: compare name; files: compare size
                    if a.is_dir && b.is_dir {
                        cmp_standard(&a.name, &b.name, case_sensitive_sort)
                    } else {
                        a.size.cmp(&b.size)
                    }
                }
                SortField::Date => time_key(a.modified).cmp(&time_key(b.modified)),
                SortField::Created => time_key(a.created)
                    .cmp(&time_key(b.created))
                    .then_with(by_name),
                SortField::Accessed => time_key(a.accessed)
                    .cmp(&time_key(b.accessed))
                    .then_with(by_name),
                SortField::Owner => by_text(&a.owner, &b.owner),
                SortField::Description => by_text(&a.description, &b.description),
                SortField::Unsorted => std::cmp::Ordering::Equal,
            };

            if sort_reverse {
                name_ord.reverse()
            } else {
                name_ord
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cmp_natural() {
        assert_eq!(
            cmp_natural("file2", "file10", false),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            cmp_natural("file10", "file2", false),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            cmp_natural("file2", "file2", false),
            std::cmp::Ordering::Equal
        );
        assert_eq!(
            cmp_natural("File2", "file2", false),
            std::cmp::Ordering::Equal
        );
        assert_eq!(
            cmp_natural("File2", "file2", true),
            std::cmp::Ordering::Less
        );
    }

    fn entry(name: &str) -> FileEntry {
        FileEntry {
            name: name.into(),
            ..FileEntry::default()
        }
    }

    fn sorted(mut entries: Vec<FileEntry>, field: SortField) -> Vec<String> {
        sort_entries(&mut entries, field, false, false, false, false);
        entries.into_iter().map(|e| e.name).collect()
    }

    /// QA-28: the reverse order left the folders at the end of the list.
    #[test]
    fn folders_stay_first_in_reverse_order() {
        let dir = |name: &str| FileEntry {
            is_dir: true,
            ..entry(name)
        };
        let mut entries = vec![
            entry("a.txt"),
            dir("x"),
            entry("b.txt"),
            dir("y"),
            dir(".."),
        ];
        sort_entries(&mut entries, SortField::Name, true, false, false, false);
        let names: Vec<String> = entries.into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["..", "y", "x", "b.txt", "a.txt"]);
    }

    /// QD-02: by extension the folders were mixed with the files, so in
    /// reverse order (`X▼`) they ended up below them.
    #[test]
    fn folders_stay_first_by_extension_in_both_directions() {
        let dir = |name: &str| FileEntry {
            is_dir: true,
            ..entry(name)
        };
        let list = || {
            vec![
                entry("b.zip"),
                dir("src"),
                entry("a.txt"),
                dir("lib.d"),
                entry("README"),
                dir(".."),
            ]
        };
        let sort = |reverse: bool, folders_by_ext: bool| {
            let mut entries = list();
            sort_entries(
                &mut entries,
                SortField::Extension,
                reverse,
                false,
                false,
                folders_by_ext,
            );
            entries.into_iter().map(|e| e.name).collect::<Vec<_>>()
        };
        assert_eq!(
            sort(false, false),
            ["..", "lib.d", "src", "README", "a.txt", "b.zip"]
        );
        assert_eq!(
            sort(true, false),
            ["..", "src", "lib.d", "b.zip", "a.txt", "README"]
        );
        // The option only orders the folders among themselves by their suffix.
        assert_eq!(
            sort(false, true),
            ["..", "src", "lib.d", "README", "a.txt", "b.zip"]
        );
        assert_eq!(
            sort(true, true),
            ["..", "lib.d", "src", "b.zip", "a.txt", "README"]
        );
    }

    #[test]
    fn creation_access_owner_and_description_sort_by_their_own_field() {
        use std::time::{Duration, UNIX_EPOCH};
        let at = |secs| Some(UNIX_EPOCH + Duration::from_secs(secs));
        let mut a = entry("a");
        let mut b = entry("b");
        let mut c = entry("c");
        // Write times say a, b, c; every other field says otherwise.
        (a.modified, b.modified, c.modified) = (at(1), at(2), at(3));
        (a.created, b.created, c.created) = (at(30), at(10), at(20));
        (a.accessed, b.accessed, c.accessed) = (at(20), at(30), at(10));
        a.owner = Some("zoe".into());
        b.owner = Some("adam".into());
        c.owner = Some("adam".into());
        a.description = Some("beta".into());
        c.description = Some("alpha".into());
        let all = vec![a, b, c];
        assert_eq!(sorted(all.clone(), SortField::Created), ["b", "c", "a"]);
        assert_eq!(sorted(all.clone(), SortField::Accessed), ["c", "a", "b"]);
        assert_eq!(
            sorted(all.clone(), SortField::Owner),
            ["b", "c", "a"],
            "ties by name"
        );
        assert_eq!(
            sorted(all, SortField::Description),
            ["b", "c", "a"],
            "no description first"
        );
    }

    #[test]
    fn test_cmp_standard() {
        assert_eq!(
            cmp_standard("file10", "file2", false),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            cmp_standard("File", "file", false),
            std::cmp::Ordering::Equal
        );
        assert_eq!(cmp_standard("File", "file", true), std::cmp::Ordering::Less);
    }
}
