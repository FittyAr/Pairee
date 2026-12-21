use std::collections::HashMap;

/// A single commit entry for display in the log.
#[derive(Debug, Clone)]
pub struct CommitInfo {
    /// Short 7-character hash
    pub hash_short: String,
    /// Full 40-character hash (used for checkout)
    pub hash_full: String,
    /// Author display name
    pub author: String,
    /// ISO date string (YYYY-MM-DD) in the local time zone
    pub date: String,
    /// First line of the commit message
    pub message: String,
    /// Branches and tags pointing at it (`HEAD`, `main`, `origin/main`,
    /// `tag: v1.0`), as `git log --decorate` shows them.
    pub refs: Vec<String>,
    /// Its cell of the commit graph (see [`crate::git::graph`]).
    pub graph: String,
}

/// Reads up to `limit` commits from the HEAD of the active branch.
#[cfg(test)]
pub fn get_log(repo: &git2::Repository, limit: usize) -> Vec<CommitInfo> {
    get_log_paged(repo, 0, limit)
}

/// Reads up to `limit` commits skipping `skip` commits from the HEAD of the active branch.
#[cfg(test)]
pub fn get_log_paged(repo: &git2::Repository, skip: usize, limit: usize) -> Vec<CommitInfo> {
    get_log_from(repo, None, skip, (limit, true)).unwrap_or_default()
}

/// Reads up to `limit` commits skipping `skip` from `start` (a branch,
/// remote branch, tag or commit; HEAD when `None`). `None` when `start`
/// names nothing. With `graph`, children always come before their parents
/// (what the graph column needs), which makes libgit2 read the whole
/// history first; without it the commits are read as the walk finds them.
pub fn get_log_from(
    repo: &git2::Repository,
    start: Option<&str>,
    skip: usize,
    (limit, graph): (usize, bool),
) -> Option<Vec<CommitInfo>> {
    let mut revwalk = match repo.revwalk() {
        Ok(r) => r,
        Err(_) => return Some(Vec::new()),
    };

    match start {
        Some(name) => {
            let commit = repo.revparse_single(name).ok()?.peel_to_commit().ok()?;
            revwalk.push(commit.id()).ok()?;
        }
        None => {
            if revwalk.push_head().is_err() {
                return Some(Vec::new());
            }
        }
    }

    if graph {
        // Children before parents, newest first: what the graph needs.
        let _ = revwalk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::TIME);
    }
    let refs = decorations(repo);
    let mut lanes = crate::git::graph::Lanes::default();
    let commits = revwalk
        .filter_map(|oid_res| {
            let oid = oid_res.ok()?;
            let commit = repo.find_commit(oid).ok()?;
            // Every commit goes through the graph, the skipped ones too, so
            // a page continues the columns of the one before it.
            let graph = lanes.row(oid, &commit.parent_ids().collect::<Vec<_>>());

            let hash_full = oid.to_string();
            let hash_short = hash_full[..7.min(hash_full.len())].to_string();

            let author = commit.author().name().unwrap_or("unknown").to_string();

            let date = commit_date(commit.author().when().seconds());

            let message = commit
                .message()
                .unwrap_or("")
                .lines()
                .next()
                .unwrap_or("")
                .to_string();

            Some(CommitInfo {
                hash_short,
                hash_full,
                author,
                date,
                message,
                refs: refs.get(&oid).cloned().unwrap_or_default(),
                graph,
            })
        })
        .skip(skip)
        .take(limit)
        .collect();
    Some(commits)
}

/// Names pointing at each commit: a detached `HEAD`, local branches,
/// remote branches (not `origin/HEAD`) and `tag: ` tags, in that order.
fn decorations(repo: &git2::Repository) -> HashMap<git2::Oid, Vec<String>> {
    let mut names: Vec<(u8, git2::Oid, String)> = Vec::new();
    if repo.head_detached().unwrap_or(false)
        && let Ok(head) = repo.head()
        && let Ok(commit) = head.peel_to_commit()
    {
        names.push((0, commit.id(), "HEAD".to_string()));
    }
    if let Ok(references) = repo.references() {
        for reference in references.flatten() {
            let Ok(name) = reference.shorthand() else {
                continue;
            };
            let rank = if reference.is_branch() {
                1
            } else if reference.is_remote() && !name.ends_with("/HEAD") {
                2
            } else if reference.is_tag() {
                3
            } else {
                continue;
            };
            let Ok(commit) = reference.peel_to_commit() else {
                continue;
            };
            let shown = if rank == 3 {
                format!("tag: {name}")
            } else {
                name.to_string()
            };
            names.push((rank, commit.id(), shown));
        }
    }
    names.sort();
    let mut by_commit: HashMap<git2::Oid, Vec<String>> = HashMap::new();
    for (_, oid, name) in names {
        by_commit.entry(oid).or_default().push(name);
    }
    by_commit
}

/// The date of a commit made `seconds` after the Unix epoch, in the local
/// time zone, as the panels and `git log` show it.
fn commit_date(seconds: i64) -> String {
    commit_date_in(seconds, &chrono::Local)
}

/// The date (`YYYY-MM-DD`) of the instant `seconds` in the time zone `zone`.
fn commit_date_in<Tz: chrono::TimeZone>(seconds: i64, zone: &Tz) -> String
where
    Tz::Offset: std::fmt::Display,
{
    chrono::DateTime::from_timestamp(seconds, 0)
        .map(|dt| dt.with_timezone(zone).format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "????-??-??".to_string())
}

#[cfg(test)]
mod date_tests {
    use super::commit_date_in;

    #[test]
    fn a_commit_date_is_shown_in_the_local_time_zone() {
        // 2026-12-07 21:41 at -03:00 is 2026-12-08 00:41 UTC.
        let seconds = 1_796_690_460;
        let utc = chrono::FixedOffset::east_opt(0).unwrap();
        let buenos_aires = chrono::FixedOffset::west_opt(3 * 3600).unwrap();
        assert_eq!(commit_date_in(seconds, &utc), "2026-12-08");
        assert_eq!(commit_date_in(seconds, &buenos_aires), "2026-12-07");
    }
}
