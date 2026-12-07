use super::*;
use crate::config::localization::t;
use std::path::Path;

#[test]
fn test_repo_init_and_discover() {
    let (dir, repo) = setup_temp_repo();
    let workdir = workdir(&repo).unwrap().to_path_buf();
    assert_eq!(
        std::fs::canonicalize(workdir).unwrap(),
        std::fs::canonicalize(dir.path()).unwrap()
    );

    let discovered = find_repo(dir.path()).unwrap();
    assert_eq!(discovered.path(), repo.path());
}

#[test]
fn test_stage_unstage_and_commit() {
    let (dir, repo) = setup_temp_repo();
    let file_path = dir.path().join("test.txt");

    // Write file
    {
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "hello world").unwrap();
    }

    // Stage file
    stage_file(&repo, "test.txt").unwrap();

    // Get status via diff
    let diff = get_file_diff(&repo, "test.txt", true).unwrap();
    assert!(diff.contains("+hello world"));

    // Commit file
    let oid = commit(&repo, "initial commit", "Test User", "test@example.com").unwrap();
    assert!(!oid.to_string().is_empty());

    // Modify file
    {
        let mut f = File::options().append(true).open(&file_path).unwrap();
        writeln!(f, "new line").unwrap();
    }

    // Diff unstaged
    let diff_unstaged = get_file_diff(&repo, "test.txt", false).unwrap();
    assert!(diff_unstaged.contains("+new line"));

    // Unstage after staging
    stage_file(&repo, "test.txt").unwrap();
    unstage_file(&repo, "test.txt").unwrap();
    let diff_unstaged_after = get_file_diff(&repo, "test.txt", false).unwrap();
    assert!(diff_unstaged_after.contains("+new line"));
}

#[test]
fn test_branches_create_rename_delete() {
    let (dir, repo) = setup_temp_repo();

    // Create initial commit first (branches need a HEAD to start)
    let file_path = dir.path().join("test.txt");
    File::create(&file_path).unwrap();
    stage_file(&repo, "test.txt").unwrap();
    commit(&repo, "init", "Test User", "test@example.com").unwrap();

    // Create branch
    create_branch(&repo, "feature-1", "HEAD").unwrap();

    // List branches
    let branches = get_branches(&repo);
    assert!(branches.iter().any(|b| b.name == "feature-1"));

    // Rename
    rename_branch(&repo, "feature-1", "feature-2").unwrap();
    let branches = get_branches(&repo);
    assert!(!branches.iter().any(|b| b.name == "feature-1"));
    assert!(branches.iter().any(|b| b.name == "feature-2"));

    // Delete
    assert_eq!(
        delete_branch(&repo, "feature-2").unwrap(),
        BranchDeletion::Deleted
    );
    let branches = get_branches(&repo);
    assert!(!branches.iter().any(|b| b.name == "feature-2"));
}

#[test]
fn an_unmerged_branch_is_kept_unless_forced() {
    let (_dir, repo) = setup_temp_repo();
    let base = write_and_commit(&repo, "a.txt", "a", "base");
    let main = current_branch(&repo);
    create_branch(&repo, "topic", "HEAD").unwrap();
    checkout_branch(&repo, "topic").unwrap();
    write_and_commit(&repo, "b.txt", "b", "topic work");
    checkout_branch(&repo, &main).unwrap();

    assert_eq!(
        delete_branch(&repo, "topic").unwrap(),
        BranchDeletion::NotMerged
    );
    assert!(repo.find_branch("topic", git2::BranchType::Local).is_ok());

    force_delete_branch(&repo, "topic").unwrap();
    assert!(repo.find_branch("topic", git2::BranchType::Local).is_err());

    // A branch whose commits HEAD contains goes without asking.
    repo.branch("merged", &repo.find_commit(base).unwrap(), false)
        .unwrap();
    assert_eq!(
        delete_branch(&repo, "merged").unwrap(),
        BranchDeletion::Deleted
    );
}

#[test]
fn test_stash() {
    let (dir, mut repo) = setup_temp_repo();
    let file_path = dir.path().join("test.txt");
    File::create(&file_path).unwrap();
    stage_file(&repo, "test.txt").unwrap();
    commit(&repo, "init", "Test User", "test@example.com").unwrap();

    // Make modifications
    {
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "modified").unwrap();
    }

    // Stash
    stash_save(&mut repo, Some("my stash"), false, &Identity::default()).unwrap();

    // List stash
    let stashes = list_stashes(&mut repo).unwrap();
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].message.contains("my stash"));

    // Apply stash
    let oid = stash_oid(&mut repo, 0);
    stash_apply(&mut repo, &oid).unwrap();

    // Drop stash
    stash_drop(&mut repo, &oid).unwrap();
    let stashes_after = list_stashes(&mut repo).unwrap();
    assert_eq!(stashes_after.len(), 0);
}

#[test]
fn test_reset_and_merge() {
    let (dir, repo) = setup_temp_repo();
    let file_path = dir.path().join("test.txt");
    File::create(&file_path).unwrap();
    stage_file(&repo, "test.txt").unwrap();
    let first_oid = commit(&repo, "init", "Test User", "test@example.com").unwrap();

    // Create second commit
    {
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "version 2").unwrap();
    }
    stage_file(&repo, "test.txt").unwrap();
    let second_oid = commit(&repo, "v2", "Test User", "test@example.com").unwrap();

    // Create branch at first commit
    create_branch(&repo, "other", &first_oid.to_string()).unwrap();

    // Reset to first commit
    reset(&repo, &first_oid.to_string(), ResetMode::Hard).unwrap();
    assert_eq!(
        repo.head().unwrap().peel_to_commit().unwrap().id(),
        first_oid
    );

    // Merge branch 'v2-branch' (fast-forward)
    create_branch(&repo, "v2-branch", &second_oid.to_string()).unwrap();
    let analysis = merge(&repo, "v2-branch", &Identity::default()).unwrap();
    assert_eq!(analysis, Outcome::FastForward);
    assert_eq!(
        repo.head().unwrap().peel_to_commit().unwrap().id(),
        second_oid
    );
}

#[test]
fn test_checkout_local_and_remote_branch() {
    let (dir, repo) = setup_temp_repo();
    let file_path = dir.path().join("file.txt");
    {
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "initial commit").unwrap();
    }
    stage_file(&repo, "file.txt").unwrap();
    let init_oid = commit(&repo, "initial", "Test User", "test@example.com").unwrap();

    let default_branch = repo.head().unwrap().shorthand().unwrap().to_string();

    // 1. Local branch creation and checkout
    create_branch(&repo, "feature-local", "HEAD").unwrap();
    let checked_out = checkout_branch(&repo, "feature-local").unwrap();
    assert_eq!(checked_out, "feature-local");
    assert_eq!(repo.head().unwrap().shorthand().ok(), Some("feature-local"));

    // 2. Switch back to default branch
    checkout_branch(&repo, &default_branch).unwrap();
    assert_eq!(
        repo.head().unwrap().shorthand().ok(),
        Some(default_branch.as_str())
    );

    // 3. Create a second commit for remote branch
    {
        let mut f = File::create(&file_path).unwrap();
        writeln!(f, "remote commit content").unwrap();
    }
    stage_file(&repo, "file.txt").unwrap();
    let remote_oid = commit(&repo, "remote feat", "Test User", "test@example.com").unwrap();

    // Reset local main back to initial commit so HEAD doesn't have the new commit
    reset(&repo, &init_oid.to_string(), ResetMode::Hard).unwrap();

    // Setup a fake remote and remote references
    repo.remote("origin", "https://example.com/repo.git")
        .unwrap();
    repo.reference(
        "refs/remotes/origin/feature-remote",
        remote_oid,
        true,
        "create remote tracking ref",
    )
    .unwrap();
    // Also create a symbolic HEAD ref to test that it is excluded from branch list
    repo.reference_symbolic(
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
        true,
        "create remote HEAD",
    )
    .unwrap();

    // Verify get_branches filters out origin/HEAD and lists origin/feature-remote
    let branches = get_branches(&repo);
    assert!(!branches.iter().any(|b| b.name.ends_with("/HEAD")));
    let remote_entry = branches
        .iter()
        .find(|b| b.name == "origin/feature-remote")
        .expect("origin/feature-remote must be in branch list");
    assert_eq!(remote_entry.remote.as_deref(), Some("origin"));

    // 4. Checkout the remote branch: should create local "feature-remote", track origin, and switch
    let checked_out_remote = checkout_branch(&repo, "origin/feature-remote").unwrap();
    assert_eq!(checked_out_remote, "feature-remote");
    assert_eq!(
        repo.head().unwrap().shorthand().ok(),
        Some("feature-remote")
    );

    // Verify local branch was created and points to remote_oid
    let local_branch = repo
        .find_branch("feature-remote", git2::BranchType::Local)
        .expect("local branch should exist");
    assert_eq!(
        local_branch.get().peel_to_commit().unwrap().id(),
        remote_oid
    );

    // Verify upstream tracking configuration
    let upstream = local_branch
        .upstream()
        .expect("upstream should be configured");
    assert_eq!(upstream.name().unwrap(), Some("origin/feature-remote"));

    // Verify working tree contains remote commit content
    let content = std::fs::read_to_string(&file_path).unwrap();
    assert!(content.contains("remote commit content"));

    // 5. Checkout again when local branch already exists: should succeed and stay on it
    let checked_out_again = checkout_branch(&repo, "origin/feature-remote").unwrap();
    assert_eq!(checked_out_again, "feature-remote");

    // 6. Test merge of a remote branch into default branch
    checkout_branch(&repo, &default_branch).unwrap();
    let merge_analysis = merge(&repo, "origin/feature-remote", &Identity::default()).unwrap();
    assert_eq!(merge_analysis, Outcome::FastForward);
    assert_eq!(
        repo.head().unwrap().peel_to_commit().unwrap().id(),
        remote_oid
    );
}

#[test]
fn test_stage_all_and_unstage_all() {
    let (dir, repo) = setup_temp_repo();
    let file1 = dir.path().join("file1.txt");
    let file2 = dir.path().join("file2.txt");

    File::create(&file1)
        .unwrap()
        .write_all(b"content 1")
        .unwrap();
    File::create(&file2)
        .unwrap()
        .write_all(b"content 2")
        .unwrap();

    let status = get_status(&repo).unwrap();
    assert_eq!(status.len(), 2);
    assert!(!status[0].is_staged);
    assert!(!status[1].is_staged);

    // Stage all
    stage_all(&repo).unwrap();
    let status = get_status(&repo).unwrap();
    assert_eq!(status.len(), 2);
    assert!(status[0].is_staged);
    assert!(status[1].is_staged);

    // Unstage all
    unstage_all(&repo).unwrap();
    let status = get_status(&repo).unwrap();
    assert_eq!(status.len(), 2);
    assert!(!status[0].is_staged);
    assert!(!status[1].is_staged);
}

#[test]
fn test_discard_file_changes() {
    let (dir, repo) = setup_temp_repo();
    let tracked_path = dir.path().join("tracked.txt");
    let untracked_path = dir.path().join("untracked.txt");

    // Commit initial tracked file
    File::create(&tracked_path)
        .unwrap()
        .write_all(b"v1 content")
        .unwrap();
    stage_file(&repo, "tracked.txt").unwrap();
    commit(&repo, "initial", "Test User", "test@example.com").unwrap();

    // Modify tracked file and create untracked file
    File::create(&tracked_path)
        .unwrap()
        .write_all(b"v2 modified")
        .unwrap();
    File::create(&untracked_path)
        .unwrap()
        .write_all(b"untracked content")
        .unwrap();

    // Stage tracked file
    stage_file(&repo, "tracked.txt").unwrap();

    // Discard tracked changes
    discard_file_changes(&repo, "tracked.txt").unwrap();
    let restored = std::fs::read_to_string(&tracked_path).unwrap();
    assert_eq!(restored, "v1 content");
    let status = get_status(&repo).unwrap();
    assert!(!status.iter().any(|s| s.path == "tracked.txt"));

    // Discard untracked file (should delete file)
    assert!(untracked_path.exists());
    discard_file_changes(&repo, "untracked.txt").unwrap();
    assert!(!untracked_path.exists());
}

#[test]
fn test_commit_amend() {
    let (dir, repo) = setup_temp_repo();
    let file_path = dir.path().join("file.txt");

    File::create(&file_path)
        .unwrap()
        .write_all(b"version 1")
        .unwrap();
    stage_file(&repo, "file.txt").unwrap();
    let init_oid = commit(&repo, "Initial commit", "Test User", "test@example.com").unwrap();

    // Modify file and stage
    File::create(&file_path)
        .unwrap()
        .write_all(b"version 2")
        .unwrap();
    stage_file(&repo, "file.txt").unwrap();

    let amended_oid =
        commit_amend(&repo, "Amended commit", "Test User", "test@example.com").unwrap();
    assert_ne!(init_oid, amended_oid);

    let head_commit = repo.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(head_commit.id(), amended_oid);
    assert_eq!(head_commit.message().unwrap(), "Amended commit");
    // Should still have no parents since init was root
    assert_eq!(head_commit.parent_count(), 0);
}

#[test]
fn test_add_to_gitignore() {
    let (dir, repo) = setup_temp_repo();
    add_to_gitignore(&repo, "*.log").unwrap();
    add_to_gitignore(&repo, "target/").unwrap();

    let gitignore_path = dir.path().join(".gitignore");
    let content = std::fs::read_to_string(gitignore_path).unwrap();
    assert!(content.contains("*.log"));
    assert!(content.contains("target/"));

    // A last rule without a trailing newline is not glued to the new one.
    std::fs::write(dir.path().join(".gitignore"), "build").unwrap();
    add_to_gitignore(&repo, "dist/").unwrap();
    let content = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
    assert_eq!(content, "build\ndist/\n");
}

#[test]
fn test_abort_merge() {
    let (dir, repo) = setup_temp_repo();
    let conflict_file = dir.path().join("conflict.txt");

    File::create(&conflict_file)
        .unwrap()
        .write_all(b"base line\n")
        .unwrap();
    stage_file(&repo, "conflict.txt").unwrap();
    commit(&repo, "base", "Test User", "test@example.com").unwrap();

    let default_branch = repo.head().unwrap().shorthand().unwrap().to_string();

    create_branch(&repo, "feature", "HEAD").unwrap();

    // Modify on default branch
    File::create(&conflict_file)
        .unwrap()
        .write_all(b"modified on default\n")
        .unwrap();
    stage_file(&repo, "conflict.txt").unwrap();
    commit(&repo, "change default", "Test User", "test@example.com").unwrap();

    // Switch to feature and modify differently
    checkout_branch(&repo, "feature").unwrap();
    File::create(&conflict_file)
        .unwrap()
        .write_all(b"modified on feature\n")
        .unwrap();
    stage_file(&repo, "conflict.txt").unwrap();
    commit(&repo, "change feature", "Test User", "test@example.com").unwrap();

    // Switch back to default and merge feature
    checkout_branch(&repo, &default_branch).unwrap();
    let analysis = merge(&repo, "feature", &Identity::default()).unwrap();
    assert_eq!(analysis, Outcome::Conflicts(vec!["conflict.txt".into()]));
    assert_eq!(repo.state(), git2::RepositoryState::Merge);

    // Abort merge
    abort_merge(&repo).unwrap();
    assert_eq!(repo.state(), git2::RepositoryState::Clean);
    let content = std::fs::read_to_string(&conflict_file).unwrap();
    assert_eq!(content.trim(), "modified on default");
}

#[test]
fn test_discard_refuses_an_untracked_nested_repository() {
    let (dir, repo) = setup_temp_repo();
    write_and_commit(&repo, "a.txt", "a", "base");
    let nested = dir.path().join("nested");
    init_repo(&nested).unwrap();
    std::fs::write(nested.join("work.txt"), "unpushed").unwrap();

    let err = discard_file_changes(&repo, "nested/").unwrap_err();

    assert_eq!(err.to_string(), t("git_error_discard_nested_repo"));
    assert!(nested.join("work.txt").exists());
}

#[test]
fn test_unstage_and_discard_take_file_names_literally() {
    let (_dir, repo) = setup_temp_repo();
    for name in ["[id].txt", "i.txt", "d.txt"] {
        write_and_commit(&repo, name, "v1", name);
    }
    for name in ["[id].txt", "i.txt", "d.txt"] {
        write_file(&repo, name, "v2");
        stage_file(&repo, name).unwrap();
    }

    unstage_file(&repo, "[id].txt").unwrap();
    let staged = |name: &str| {
        get_status(&repo)
            .unwrap()
            .iter()
            .any(|s| s.path == name && s.is_staged)
    };
    assert!(!staged("[id].txt"));
    assert!(staged("i.txt") && staged("d.txt"), "siblings stay staged");

    write_file(&repo, "i.txt", "v3");
    discard_file_changes(&repo, "[id].txt").unwrap();
    assert_eq!(read_file(&repo, "[id].txt"), "v1");
    assert_eq!(
        read_file(&repo, "i.txt"),
        "v3",
        "a sibling is not discarded"
    );
}

#[test]
fn test_unstage_a_new_file_removes_it_from_the_index_only() {
    let (_dir, repo) = setup_temp_repo();
    write_and_commit(&repo, "a.txt", "a", "base");
    write_file(&repo, "new.txt", "new");
    stage_file(&repo, "new.txt").unwrap();

    unstage_file(&repo, "new.txt").unwrap();

    assert!(
        repo.index()
            .unwrap()
            .get_path(Path::new("new.txt"), 0)
            .is_none()
    );
    assert_eq!(read_file(&repo, "new.txt"), "new");
}

#[test]
fn test_amend_keeps_the_original_author() {
    let (_dir, repo) = setup_temp_repo();
    write_file(&repo, "a.txt", "a");
    stage_file(&repo, "a.txt").unwrap();
    commit(&repo, "by someone", "Original Author", "orig@example.com").unwrap();

    let oid = commit_amend(&repo, "reworded", "", "").unwrap();

    let amended = repo.find_commit(oid).unwrap();
    assert_eq!(amended.author().email().ok(), Some("orig@example.com"));
    assert_eq!(amended.committer().email().ok(), Some("test@example.com"));
    assert_eq!(amended.message().ok(), Some("reworded"));
}
