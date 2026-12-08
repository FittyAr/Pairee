//! The submission's decisions against mocked GitHub answers (never the
//! network), the refspec guard, and a push into a local bare repository.

use super::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;

/// GitHub as a table of answers by `"<METHOD> <path>"`; anything else is
/// a 404. Every call is recorded, with the body of each POST.
#[derive(Default)]
struct Mock {
    answers: HashMap<String, (u16, Value)>,
    calls: RefCell<Vec<(String, Value)>>,
}

impl Mock {
    fn answer(mut self, call: &str, status: u16, body: Value) -> Self {
        self.answers.insert(call.to_string(), (status, body));
        self
    }

    fn reply(&self, call: String, body: Value) -> anyhow::Result<ApiResponse> {
        let (status, answer) = self
            .answers
            .get(&call)
            .cloned()
            .unwrap_or((404, Value::Null));
        self.calls.borrow_mut().push((call, body));
        Ok(ApiResponse {
            status,
            body: answer,
        })
    }

    fn called(&self, call: &str) -> bool {
        self.calls.borrow().iter().any(|(c, _)| c == call)
    }

    fn body_of(&self, call: &str) -> Value {
        let calls = self.calls.borrow();
        let found = calls.iter().find(|(c, _)| c == call);
        found.map(|(_, body)| body.clone()).expect(call)
    }
}

impl GitHubApi for Mock {
    async fn get(&self, path: &str) -> anyhow::Result<ApiResponse> {
        self.reply(format!("GET {path}"), Value::Null)
    }
    async fn post(&self, path: &str, body: Value) -> anyhow::Result<ApiResponse> {
        self.reply(format!("POST {path}"), body)
    }
}

const SUBMISSION: Submission<'static> = Submission {
    name: "hash-check",
    version: "1.0.0",
    message: "Add hash-check",
};

/// The official repository as `GET /repos/FittyAr/Pairee` shows it to an
/// account with the `push` permission given.
fn upstream_repo(push: bool) -> Value {
    json!({
        "full_name": "FittyAr/Pairee",
        "owner": { "login": "FittyAr" },
        "permissions": { "admin": false, "maintain": false, "push": push, "pull": true },
    })
}

fn github(login: &str, push: bool) -> Mock {
    Mock::default()
        .answer("GET /user", 200, json!({ "login": login }))
        .answer("GET /repos/FittyAr/Pairee", 200, upstream_repo(push))
        .answer(
            "POST /repos/FittyAr/Pairee/pulls",
            201,
            json!({ "html_url": "https://github.com/FittyAr/Pairee/pull/21" }),
        )
}

/// Runs the submission with a push that only records its plan.
async fn submit(api: &Mock) -> (anyhow::Result<String>, Option<PushPlan>) {
    let pushed = RefCell::new(None);
    let result = submit_with(api, &SUBMISSION, |plan| {
        // Whatever the route, the refspec passes the guard.
        push_refspec(&plan.branch, plan.force)?;
        *pushed.borrow_mut() = Some(plan.clone());
        Ok(())
    })
    .await;
    (result, pushed.into_inner())
}

/// The repository's owner cannot fork it: a new branch of the official
/// repository (the first free name, never forced) and a pull request from
/// it. Nothing is pushed to `plugin-registry`, and no fork is asked for.
#[tokio::test]
async fn the_owner_submits_from_a_new_branch_of_the_official_repository() {
    let api = github("fittyar", true).answer(
        "GET /repos/FittyAr/Pairee/branches/plugin/hash-check-1.0.0",
        200,
        json!({ "name": "plugin/hash-check-1.0.0" }),
    );
    let (result, plan) = submit(&api).await;
    assert!(result.unwrap().contains("/pull/21"));
    let plan = plan.expect("pushed");
    assert_eq!(plan.url, "https://github.com/FittyAr/Pairee.git");
    assert_eq!(
        plan.branch, "plugin/hash-check-1.0.0-2",
        "the taken name is skipped"
    );
    assert!(!plan.force, "never forced in the official repository");
    assert!(!api.called("POST /repos/FittyAr/Pairee/forks"));
    let pr = api.body_of("POST /repos/FittyAr/Pairee/pulls");
    assert_eq!(pr["head"], "plugin/hash-check-1.0.0-2");
    assert_eq!(pr["base"], "plugin-registry");
    assert_eq!(pr["body"], "Add hash-check");
}

/// A collaborator (push permission, not the owner) takes the same path.
#[tokio::test]
async fn a_collaborator_also_submits_from_a_new_branch() {
    let api = github("helper", true);
    let (result, plan) = submit(&api).await;
    result.unwrap();
    let plan = plan.unwrap();
    assert_eq!(plan.url, "https://github.com/FittyAr/Pairee.git");
    assert_eq!(plan.branch, "plugin/hash-check-1.0.0");
    assert!(!api.called("POST /repos/FittyAr/Pairee/forks"));
}

/// Anyone else pushes the branch to their fork and opens the pull request
/// from `<login>:<branch>`.
#[tokio::test]
async fn anyone_else_submits_from_their_fork() {
    let api = github("alice", false)
        .answer(
            "POST /repos/FittyAr/Pairee/forks",
            202,
            json!({ "full_name": "alice/Pairee", "owner": { "login": "alice" } }),
        )
        .answer(
            "GET /repos/alice/Pairee",
            200,
            json!({ "full_name": "alice/Pairee" }),
        );
    let (result, plan) = submit(&api).await;
    result.unwrap();
    let plan = plan.unwrap();
    assert_eq!(plan.url, "https://github.com/alice/Pairee.git");
    assert_eq!(plan.branch, "plugin/hash-check-1.0.0");
    assert!(plan.force, "the fork's branch is the user's own stage");
    assert_eq!(plan.user, "alice");
    let pr = api.body_of("POST /repos/FittyAr/Pairee/pulls");
    assert_eq!(pr["head"], "alice:plugin/hash-check-1.0.0");
    assert_eq!(pr["base"], "plugin-registry");
    assert!(!api.called("GET /repos/FittyAr/Pairee/branches/plugin/hash-check-1.0.0"));
}

/// GitHub answers a fork request of one's own repository with the
/// repository itself: that is the official one, so a new branch there.
#[tokio::test]
async fn a_fork_that_is_the_official_repository_is_not_pushed_as_a_fork() {
    let mut repo = upstream_repo(false);
    repo["owner"]["login"] = json!("pairee-org");
    let api = github("FittyAr", false)
        .answer("GET /repos/FittyAr/Pairee", 200, repo)
        .answer(
            "POST /repos/FittyAr/Pairee/forks",
            202,
            json!({ "full_name": "FittyAr/Pairee" }),
        );
    let (result, plan) = submit(&api).await;
    result.unwrap();
    let plan = plan.unwrap();
    assert_eq!(plan.url, "https://github.com/FittyAr/Pairee.git");
    assert_eq!(plan.branch, "plugin/hash-check-1.0.0");
    assert!(!plan.force);
}

/// When the branch names cannot be checked, or the account cannot be
/// read, nothing is pushed and no pull request is opened.
#[tokio::test]
async fn nothing_is_pushed_when_the_route_is_unclear() {
    let api = github("FittyAr", true).answer(
        "GET /repos/FittyAr/Pairee/branches/plugin/hash-check-1.0.0",
        500,
        Value::Null,
    );
    let (result, plan) = submit(&api).await;
    assert!(result.is_err());
    assert_eq!(plan, None);
    assert!(!api.called("POST /repos/FittyAr/Pairee/pulls"));

    let api = Mock::default().answer("GET /user", 401, Value::Null);
    let (result, plan) = submit(&api).await;
    assert!(result.is_err());
    assert_eq!(plan, None);

    let api = github("alice", false).answer("GET /repos/FittyAr/Pairee", 404, Value::Null);
    let (result, plan) = submit(&api).await;
    assert!(result.is_err(), "the official repository must be readable");
    assert_eq!(plan, None);
    assert!(!api.called("POST /repos/FittyAr/Pairee/forks"));
}

#[test]
fn the_guard_refuses_protected_and_ambiguous_destinations() {
    for refspec in [
        "+refs/heads/plugin-registry:refs/heads/plugin-registry",
        "refs/heads/plugin-registry:refs/heads/plugin-registry",
        "refs/heads/plugin-registry",
        "refs/heads/x:refs/heads/Plugin-Registry",
        "refs/heads/x:refs/heads/main",
        "refs/heads/x:refs/heads/MASTER",
        "refs/heads/x:plugin-registry",
        "refs/heads/x:refs/heads/*",
        "refs/heads/x:refs/tags/v1",
        "refs/heads/x:",
    ] {
        assert!(guard_refspec(refspec).is_err(), "{refspec}");
    }
    for branch in ["plugin-registry", "master", "main", "Main"] {
        assert!(push_refspec(branch, false).is_err(), "{branch}");
        assert!(push_refspec(branch, true).is_err(), "{branch}");
    }
    assert_eq!(
        push_refspec("plugin/demo-1.0.0", false).unwrap(),
        "refs/heads/plugin-registry:refs/heads/plugin/demo-1.0.0"
    );
    assert!(
        push_refspec("plugin/demo-1.0.0", true)
            .unwrap()
            .starts_with('+')
    );
}

#[test]
fn branch_names_are_valid_git_names() {
    assert_eq!(
        submission_branch("hash-check", "1.0.0"),
        "plugin/hash-check-1.0.0"
    );
    assert_eq!(
        submission_branch("x", "1.0.0+build 5"),
        "plugin/x-1.0.0-build-5"
    );
    let odd = submission_branch("x", "1..2.");
    assert!(!odd.contains("..") && !odd.ends_with('.'), "{odd}");
    for branch in [
        submission_branch("x", "1..2."),
        submission_branch("x", "~^:?"),
    ] {
        assert!(git2::Branch::name_is_valid(&branch).unwrap(), "{branch}");
    }
}

#[test]
fn the_manual_instructions_push_a_new_branch_not_the_registry_branch() {
    let text = manual_instructions(std::path::Path::new("clone"), "demo", "1.0.0");
    assert!(text.contains("refs/heads/plugin/demo-1.0.0"), "{text}");
    assert!(text.contains("\"clone\""), "{text}");
    assert!(!text.contains("push myfork plugin-registry"), "{text}");
    assert!(
        !text.contains("{dir}") && !text.contains("{branch}"),
        "{text}"
    );
}

/// The real push, into a local bare repository: the new branch is
/// created and `plugin-registry` there is left alone; a plan that names a
/// protected branch pushes nothing.
#[test]
fn the_push_creates_only_the_new_branch() {
    let root = tempfile::tempdir().unwrap();
    let remote_dir = root.path().join("remote.git");
    let remote = git2::Repository::init_bare(&remote_dir).unwrap();
    let clone_dir = root.path().join("clone");
    let clone = git2::Repository::init(&clone_dir).unwrap();
    let sig = git2::Signature::now("t", "t@example.com").unwrap();
    let commit = |repo: &git2::Repository, file: &str| {
        std::fs::write(clone_dir.join(file), file).unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(std::path::Path::new(file)).unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let parents: Vec<git2::Commit> = repo
            .head()
            .ok()
            .and_then(|h| h.peel_to_commit().ok())
            .into_iter()
            .collect();
        let parents: Vec<&git2::Commit> = parents.iter().collect();
        repo.commit(
            Some("refs/heads/plugin-registry"),
            &sig,
            &sig,
            file,
            &tree,
            &parents,
        )
        .unwrap()
    };
    clone.set_head("refs/heads/plugin-registry").unwrap();
    let published = commit(&clone, "index.toml");
    clone
        .find_remote("origin")
        .or_else(|_| clone.remote("origin", remote_dir.to_str().unwrap()))
        .unwrap()
        .push(
            &["refs/heads/plugin-registry:refs/heads/plugin-registry"],
            None,
        )
        .unwrap();
    let packaged = commit(&clone, "plugin.toml");

    let url = remote_dir.to_str().unwrap().to_string();
    let plan = |branch: &str| PushPlan {
        url: url.clone(),
        branch: branch.into(),
        force: false,
        pr_head: branch.into(),
        user: "me".into(),
    };
    for protected in ["plugin-registry", "main"] {
        assert!(push_branch(&clone_dir, &plan(protected), "token").is_err());
    }
    let tip = |name: &str| remote.refname_to_id(&format!("refs/heads/{name}")).ok();
    assert_eq!(tip("plugin-registry"), Some(published), "untouched");
    assert_eq!(tip("main"), None);

    push_branch(&clone_dir, &plan("plugin/demo-1.0.0"), "token").unwrap();
    assert_eq!(tip("plugin/demo-1.0.0"), Some(packaged));
    assert_eq!(tip("plugin-registry"), Some(published), "still untouched");
}

#[test]
fn a_ref_the_server_refuses_is_reported() {
    assert_eq!(rejected_ref("refs/heads/x", None), None);
    let why = rejected_ref("refs/heads/x", Some("protected branch")).unwrap();
    assert!(why.contains("refs/heads/x") && why.contains("protected branch"));
    assert_eq!(MAX_CREDENTIAL_ATTEMPTS, 1);
}

#[tokio::test]
async fn polling_stops_at_the_first_answer_and_gives_up() {
    let calls = std::cell::Cell::new(0);
    let found = poll(5, std::time::Duration::ZERO, || {
        calls.set(calls.get() + 1);
        let n = calls.get();
        async move { (n == 3).then_some(n) }
    })
    .await;
    assert_eq!(found, Some(3));
    assert_eq!(calls.get(), 3);
    let never: Option<()> = poll(2, std::time::Duration::ZERO, || async { None }).await;
    assert_eq!(never, None);
}
