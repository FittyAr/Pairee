//! Round-trip tests (create → list → extract) for every native format and
//! for the format dispatcher.

use super::test_fixtures::{SAMPLE_TREE, expected, run, snapshot, write_tar_gz, write_tree};
use super::*;

/// Extracts `archive` with the format dispatcher into a fresh `out/` folder
/// and returns that folder's file snapshot.
fn extract_all(archive: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let dest = archive.parent().unwrap().join("out");
    run(|report| extract_archive(archive, &dest, report)).unwrap();
    snapshot(&dest)
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.iter_mut().for_each(|n| *n = n.replace('\\', "/"));
    names.sort();
    names
}

#[test]
fn detect_format_uses_case_insensitive_extension() {
    let cases = [
        ("a.zip", "zip"),
        ("a.ZIP", "zip"),
        ("a.tar.gz", "targz"),
        ("a.tgz", "targz"),
        ("a.tar", "tar"),
        ("a.tar.bz2", "tarbz2"),
        ("a.TBZ2", "tarbz2"),
        ("a.tar.xz", "tarxz"),
        ("a.txz", "tarxz"),
        ("a.tar.zst", "tarzst"),
        ("a.TZST", "tarzst"),
        ("a.7z", "7z"),
        ("a.rar", "RAR"),
        ("a.ISO", "ISO"),
        ("a.cab", "CAB"),
        ("a.7z.001", "Split"),
        ("a.txt", "none"),
        ("noext", "none"),
    ];
    for (name, want) in cases {
        let got = match detect_format(Path::new(name)) {
            ArchiveFormat::Zip => "zip",
            ArchiveFormat::Tar => "tar",
            ArchiveFormat::TarGz => "targz",
            ArchiveFormat::TarBz2 => "tarbz2",
            ArchiveFormat::TarXz => "tarxz",
            ArchiveFormat::TarZst => "tarzst",
            ArchiveFormat::SevenZ => "7z",
            ArchiveFormat::External(label) => label,
            ArchiveFormat::Unsupported => "none",
        };
        assert_eq!(got, want, "{name}");
    }
}

#[test]
fn unsupported_formats_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, b"plain").unwrap();
    assert!(list_archive_files(&path).is_err());
    assert!(run(|report| extract_archive(&path, dir.path(), report)).is_err());
}

#[test]
fn zip_round_trip_preserves_folder_and_loose_file() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("project");
    write_tree(&src, SAMPLE_TREE);
    let loose = dir.path().join("loose.txt");
    std::fs::write(&loose, b"loose").unwrap();

    let archive = dir.path().join("bundle.zip");
    run(|report| compress_zip(vec![src.clone(), loose.clone()], &archive, report)).unwrap();

    let listed = sorted(list_archive_files(&archive).unwrap());
    for (rel, _) in SAMPLE_TREE {
        assert!(listed.contains(&format!("project/{rel}")), "{listed:?}");
    }
    assert!(listed.contains(&"loose.txt".to_string()), "{listed:?}");

    let mut want = expected(SAMPLE_TREE, Some("project"));
    want.insert("loose.txt".into(), b"loose".to_vec());
    assert_eq!(extract_all(&archive), want);
}

#[test]
fn tar_gz_round_trip_restores_all_files() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("bundle.tar.gz");
    write_tar_gz(&archive, SAMPLE_TREE);

    let listed = sorted(list_archive_files(&archive).unwrap());
    let want_names: Vec<String> = SAMPLE_TREE.iter().map(|(r, _)| r.to_string()).collect();
    assert_eq!(listed, sorted(want_names));

    assert_eq!(extract_all(&archive), expected(SAMPLE_TREE, None));
}

#[test]
fn seven_z_round_trip_restores_all_files() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("project");
    write_tree(&src, SAMPLE_TREE);

    let archive = dir.path().join("bundle.7z");
    sevenz_rust2::compress_to_path(&src, &archive).unwrap();

    let listed = sorted(list_archive_files(&archive).unwrap());
    for (rel, _) in SAMPLE_TREE {
        assert!(listed.contains(&rel.to_string()), "{listed:?}");
    }

    assert_eq!(extract_all(&archive), expected(SAMPLE_TREE, None));
}

#[test]
fn extraction_stops_when_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("bundle.tar.gz");
    write_tar_gz(&archive, SAMPLE_TREE);
    let dest = dir.path().join("out");

    let mut report = crate::fs::progress::ArchiveReport::detached(true);
    assert!(extract_archive(&archive, &dest, &mut report).is_err());
    assert!(!dest.join("a.txt").exists());
}

/// A compressed tar opens with the native tar reader; a bare compressed
/// file through 7-Zip (a folder holding that one file).
#[test]
fn compressed_tars_and_single_files_are_browsable() {
    let tar = browsable_reader(Path::new("a.tar.gz")).unwrap() as *const dyn ArchiveReader;
    for name in [
        "a.tar.bz2",
        "a.tbz",
        "a.tar.xz",
        "a.TXZ",
        "a.tgz",
        "a.rar",
        "a.iso",
    ] {
        assert!(is_browsable(Path::new(name)), "{name}");
    }
    for name in ["notes.txt.bz2", "dump.xz", "file.gz"] {
        let reader = browsable_reader(Path::new(name)).unwrap() as *const dyn ArchiveReader;
        assert!(!std::ptr::addr_eq(reader, tar), "{name}");
        assert!(
            std::ptr::addr_eq(reader, &EXTERNAL as &dyn ArchiveReader as *const _),
            "{name}"
        );
    }
    assert!(!is_browsable(Path::new("notes.txt")));
}

#[test]
fn bzip2_and_xz_tars_list_and_extract() {
    use super::test_fixtures::{write_tar_bz2, write_tar_xz};
    let writers: [(&str, crate::fs::vfs::contract::ArchiveWriter); 2] =
        [("t.tar.bz2", write_tar_bz2), ("t.tar.xz", write_tar_xz)];
    for (name, write) in writers {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join(name);
        write(&archive, SAMPLE_TREE);
        let mut listed = list_archive_files(&archive).unwrap();
        listed.sort();
        assert_eq!(listed, ["a.txt", "sub/b.txt", "sub/deeper/c.bin"], "{name}");
        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        run(|report| extract_archive(&archive, &out, report)).unwrap();
        assert_eq!(snapshot(&out), expected(SAMPLE_TREE, None), "{name}");
    }
}

/// A tar updated with `tar -u` holds several entries of one name; the
/// last is the file, for listings, reads and extraction alike.
#[test]
fn the_last_of_duplicate_tar_entries_wins() {
    use crate::fs::vfs::Vfs;
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("u.tar");
    super::test_fixtures::write_tar(&archive, &[("a.txt", b"old"), ("a.txt", b"newer")]);
    let vfs = ArchiveVfs::open(archive.clone()).unwrap();
    let entry = archive.join("a.txt");
    assert_eq!(vfs.stat(&entry).unwrap().size, 5);
    assert_eq!(vfs.read_prefix(&entry, 64).unwrap(), b"newer");
    assert_eq!(extract_all(&archive)["a.txt"], b"newer");
}
