use super::progress_status;
use crate::app::state::DevProgress;
use crate::config::localization::t;
use tokio::sync::mpsc::UnboundedSender;

pub fn commit_registry_changes_with_progress(
    message: &str,
    progress: Option<UnboundedSender<DevProgress>>,
) -> anyhow::Result<()> {
    progress_status(&progress, t("plugin_dev_progress_staging"));
    let temp_dir = crate::plugin::developer_tool::temp_registry_dir();
    let repo = git2::Repository::open(&temp_dir)?;

    let mut index = repo.index()?;
    index.add_all(["."], git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;

    let oid = index.write_tree()?;
    let tree = repo.find_tree(oid)?;

    // Try to get signature from git config, fallback if none
    let signature = match repo.signature() {
        Ok(s) => s,
        Err(_) => git2::Signature::now("Pairee Developer", "dev@pairee.org").map_err(|e| {
            anyhow::anyhow!(
                crate::config::localization::t("plugin_dev_signature_failed")
                    .replace("{}", &e.to_string())
            )
        })?,
    };

    let parent_commit = repo.head()?.peel_to_commit()?;

    progress_status(&progress, t("plugin_dev_progress_committing"));
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &tree,
        &[&parent_commit],
    )?;

    Ok(())
}

/// Longest a single GitHub API request may take.
const GITHUB_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// The official repository, and its branch submissions are merged into
/// (always through a reviewed pull request).
const UPSTREAM: &str = "FittyAr/Pairee";
const REGISTRY_BRANCH: &str = "plugin-registry";

/// Branches a submission never pushes to, in any repository: pushing to
/// them would publish (and get signed) without review.
const PROTECTED_BRANCHES: &[&str] = &[REGISTRY_BRANCH, "master", "main"];

/// Names tried for a new branch in the official repository
/// (`plugin/<name>-<version>`, then `-2`, `-3`...).
const MAX_BRANCH_TRIES: usize = 20;

/// How many times git may ask for credentials. The token is one fixed
/// secret: when the first try is refused, asking again would only loop.
const MAX_CREDENTIAL_ATTEMPTS: usize = 1;

/// A GitHub API answer: its status and JSON body (`Null` when not JSON).
#[derive(Debug, Clone)]
struct ApiResponse {
    status: u16,
    body: serde_json::Value,
}

impl ApiResponse {
    fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// The GitHub REST API as the submission uses it; `path` is relative to
/// `https://api.github.com`. The tests answer with mocked responses.
trait GitHubApi {
    async fn get(&self, path: &str) -> anyhow::Result<ApiResponse>;
    async fn post(&self, path: &str, body: serde_json::Value) -> anyhow::Result<ApiResponse>;
}

/// The real API, authenticated with the user's token.
struct Http {
    client: reqwest::Client,
    token: String,
}

impl Http {
    fn request(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request
            .header("User-Agent", "Pairee-Submit-Wizard")
            .header("Authorization", format!("token {}", self.token))
            .header("Accept", "application/vnd.github.v3+json")
    }

    async fn answer(request: reqwest::RequestBuilder) -> anyhow::Result<ApiResponse> {
        let response = request.send().await?;
        let status = response.status().as_u16();
        let body = response.json().await.unwrap_or(serde_json::Value::Null);
        Ok(ApiResponse { status, body })
    }
}

impl GitHubApi for Http {
    async fn get(&self, path: &str) -> anyhow::Result<ApiResponse> {
        let url = format!("https://api.github.com{path}");
        Self::answer(self.request(self.client.get(url))).await
    }

    async fn post(&self, path: &str, body: serde_json::Value) -> anyhow::Result<ApiResponse> {
        let url = format!("https://api.github.com{path}");
        Self::answer(self.request(self.client.post(url)).json(&body)).await
    }
}

/// The plugin being submitted.
#[derive(Debug, Clone, Copy)]
pub struct Submission<'a> {
    pub name: &'a str,
    pub version: &'a str,
    /// The commit description, used as the pull request's text.
    pub message: &'a str,
}

/// Where the packaged registry is pushed, and the pull request's head.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PushPlan {
    /// `https://github.com/<owner>/<repo>.git`
    url: String,
    /// The new branch (never a protected one).
    branch: String,
    /// Whether an existing branch of that name may be replaced: only in the
    /// user's own fork, never in the official repository.
    force: bool,
    /// The pull request's `head`: `<fork owner>:<branch>`, or the branch
    /// alone in the official repository.
    pr_head: String,
    /// The token's account, the user name git sends with it.
    user: String,
}

/// `plugin/<name>-<version>`, with anything a branch name may not hold
/// replaced by `-`.
pub fn submission_branch(name: &str, version: &str) -> String {
    let mut branch = String::from("plugin/");
    for c in format!("{name}-{version}").chars() {
        let keep = c.is_ascii_alphanumeric()
            || matches!(c, '-' | '_')
            || (c == '.' && !branch.ends_with('.') && !branch.ends_with('/'));
        branch.push(if keep { c } else { '-' });
    }
    while branch.ends_with('.') {
        branch.pop();
        branch.push('-');
    }
    branch
}

/// The refspec that pushes the clone's registry branch to `branch`.
/// Refused when the destination is a protected branch (see
/// [`guard_refspec`]).
fn push_refspec(branch: &str, force: bool) -> anyhow::Result<String> {
    let refspec = format!(
        "{}refs/heads/{REGISTRY_BRANCH}:refs/heads/{branch}",
        if force { "+" } else { "" }
    );
    guard_refspec(&refspec)?;
    Ok(refspec)
}

/// The hard guard of every submission push: the destination must be a
/// full `refs/heads/<branch>` name (a short name could resolve to any
/// ref), one branch (no pattern), and never `plugin-registry`, `master` or
/// `main`, in any case. A push there would publish without review.
fn guard_refspec(refspec: &str) -> anyhow::Result<()> {
    let spec = refspec.strip_prefix('+').unwrap_or(refspec);
    let destination = spec.rsplit_once(':').map_or(spec, |(_, dst)| dst);
    let branch = destination.strip_prefix("refs/heads/").unwrap_or("");
    let protected = PROTECTED_BRANCHES
        .iter()
        .any(|p| branch.eq_ignore_ascii_case(p));
    if branch.is_empty() || branch.contains('*') || protected {
        anyhow::bail!(
            "refusing to push to '{destination}': a submission only pushes to a new branch and opens a pull request"
        );
    }
    Ok(())
}

/// The login of the token's account.
async fn login(api: &impl GitHubApi) -> anyhow::Result<String> {
    let user = api.get("/user").await?;
    if !user.is_success() {
        anyhow::bail!(t("plugin_dev_err_user_profile").replace("{}", &user.status.to_string()));
    }
    user.body["login"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!(t("plugin_dev_err_username_not_found")))
}

/// `true` when the account owns the official repository or may push to it
/// (a collaborator): GitHub does not fork a repository into its owner, so
/// such an account submits from a branch of the repository itself.
fn pushes_upstream(login: &str, repo: &serde_json::Value) -> bool {
    let owner = repo["owner"]["login"].as_str().unwrap_or_default();
    let allowed = |what: &str| repo["permissions"][what].as_bool().unwrap_or(false);
    owner.eq_ignore_ascii_case(login) || allowed("push") || allowed("maintain") || allowed("admin")
}

/// The first `plugin/<name>-<version>[-N]` branch the official repository
/// does not have yet.
async fn free_upstream_branch(api: &impl GitHubApi, base: &str) -> anyhow::Result<String> {
    for n in 1..=MAX_BRANCH_TRIES {
        let branch = if n == 1 {
            base.to_string()
        } else {
            format!("{base}-{n}")
        };
        let found = api
            .get(&format!("/repos/{UPSTREAM}/branches/{branch}"))
            .await?;
        match found.status {
            404 => return Ok(branch),
            200 => continue,
            status => anyhow::bail!(t("plugin_dev_err_branch_check").replacen(
                "{}",
                &status.to_string(),
                1
            )),
        }
    }
    anyhow::bail!(t("plugin_dev_err_no_free_branch").replacen("{}", base, 1))
}

/// Waits (up to a minute) until GitHub has finished creating the fork
/// `full_name`; forking is asynchronous, so it answers 404 for a while.
async fn wait_for_fork(api: &impl GitHubApi, full_name: &str) -> anyhow::Result<()> {
    let path = format!("/repos/{full_name}");
    let ready = poll(30, std::time::Duration::from_secs(2), || async {
        let response = api.get(&path).await.ok()?;
        response.is_success().then_some(())
    })
    .await;
    ready.ok_or_else(|| anyhow::anyhow!(t("plugin_dev_err_fork_timeout")))
}

/// Decides where the submission goes. Always a new branch and a pull
/// request against `plugin-registry`:
/// * the owner of the official repository, or an account that may push to
///   it, gets a new, unused branch there (never forced);
/// * anyone else pushes the branch to their fork, as before.
async fn plan_push(api: &impl GitHubApi, submission: &Submission<'_>) -> anyhow::Result<PushPlan> {
    let login = login(api).await?;
    let repo = api.get(&format!("/repos/{UPSTREAM}")).await?;
    if !repo.is_success() {
        anyhow::bail!(t("plugin_dev_err_upstream").replacen("{}", &repo.status.to_string(), 1));
    }
    let base = submission_branch(submission.name, submission.version);
    let upstream = || async {
        let branch = free_upstream_branch(api, &base).await?;
        anyhow::Ok(PushPlan {
            url: format!("https://github.com/{UPSTREAM}.git"),
            pr_head: branch.clone(),
            branch,
            force: false,
            user: login.clone(),
        })
    };
    if pushes_upstream(&login, &repo.body) {
        return upstream().await;
    }

    let fork = api
        .post(&format!("/repos/{UPSTREAM}/forks"), serde_json::json!({}))
        .await?;
    if !fork.is_success() {
        anyhow::bail!(t("plugin_dev_err_fork").replace("{}", &fork.status.to_string()));
    }
    let full_name = fork.body["full_name"]
        .as_str()
        .map_or_else(|| format!("{login}/Pairee"), str::to_owned);
    // GitHub answers a fork of one's own repository with that repository:
    // it is not a fork, so its branches are the official ones.
    if full_name.eq_ignore_ascii_case(UPSTREAM) {
        return upstream().await;
    }
    wait_for_fork(api, &full_name).await?;
    let owner = full_name.split('/').next().unwrap_or(&login).to_string();
    Ok(PushPlan {
        url: format!("https://github.com/{full_name}.git"),
        pr_head: format!("{owner}:{base}"),
        branch: base,
        force: true,
        user: login,
    })
}

/// The reason a push of `refname` was rejected, from the server's per-ref
/// status (`None`: accepted). A push can succeed as a whole while the
/// server refuses a ref (protected branch, hook), which `push` alone does
/// not report.
fn rejected_ref(refname: &str, status: Option<&str>) -> Option<String> {
    status.map(|why| format!("{refname}: {why}"))
}

/// Pushes the registry branch of the clone in `temp_dir` as `plan` says.
/// The token is handed to git through the credentials callback, so it is
/// never stored in the clone's `.git/config` remote URL nor shown in an
/// error. A refused credential or a ref the server rejects is an error.
fn push_branch(temp_dir: &std::path::Path, plan: &PushPlan, token: &str) -> anyhow::Result<()> {
    let refspec = push_refspec(&plan.branch, plan.force)?;
    let repo = git2::Repository::open(temp_dir)?;
    let mut remote = repo.remote_anonymous(&plan.url)?;
    let rejected = std::cell::RefCell::new(Vec::new());
    let mut callbacks = git2::RemoteCallbacks::new();
    let mut attempts = 0;
    callbacks.credentials(|_, _, allowed| {
        attempts += 1;
        if attempts > MAX_CREDENTIAL_ATTEMPTS || !allowed.is_user_pass_plaintext() {
            return Err(git2::Error::from_str(
                "GitHub refused the token (check that it is valid and can push to the repository)",
            ));
        }
        git2::Cred::userpass_plaintext(&plan.user, token)
    });
    callbacks.push_update_reference(|refname, status| {
        if let Some(why) = rejected_ref(refname, status) {
            rejected.borrow_mut().push(why);
        }
        Ok(())
    });
    let mut push_options = git2::PushOptions::new();
    push_options.remote_callbacks(callbacks);
    // The guard once more, on the exact refspec handed to git.
    guard_refspec(&refspec)?;
    remote.push(&[refspec.as_str()], Some(&mut push_options))?;
    let rejected = rejected.take();
    if !rejected.is_empty() {
        anyhow::bail!(
            "{}",
            t("plugin_dev_err_push_rejected").replacen("{}", &rejected.join("; "), 1)
        );
    }
    Ok(())
}

/// Calls `check` up to `attempts` times, `interval` apart, until it
/// yields a value.
async fn poll<T, Fut: std::future::Future<Output = Option<T>>>(
    attempts: u32,
    interval: std::time::Duration,
    mut check: impl FnMut() -> Fut,
) -> Option<T> {
    for attempt in 0..attempts {
        if let Some(found) = check().await {
            return Some(found);
        }
        if attempt + 1 < attempts {
            tokio::time::sleep(interval).await;
        }
    }
    None
}

/// Opens the pull request of `plan` against `plugin-registry`.
async fn open_pull_request(
    api: &impl GitHubApi,
    submission: &Submission<'_>,
    plan: &PushPlan,
) -> anyhow::Result<String> {
    let payload = serde_json::json!({
        "title": format!("Add/Update plugin {} {}", submission.name, submission.version),
        "head": plan.pr_head,
        "base": REGISTRY_BRANCH,
        "body": submission.message,
    });
    let pr = api
        .post(&format!("/repos/{UPSTREAM}/pulls"), payload)
        .await?;
    if pr.is_success() {
        let html_url = pr.body["html_url"].as_str().unwrap_or_default();
        return Ok(t("plugin_dev_pr_created").replace("{}", html_url));
    }
    anyhow::bail!(
        t("plugin_dev_err_pr")
            .replacen("{}", &pr.status.to_string(), 1)
            .replacen("{}", &pr.body.to_string(), 1)
    )
}

/// Plans the push, pushes with `push` and opens the pull request.
async fn submit_with(
    api: &impl GitHubApi,
    submission: &Submission<'_>,
    push: impl FnOnce(&PushPlan) -> anyhow::Result<()>,
) -> anyhow::Result<String> {
    let plan = plan_push(api, submission).await?;
    push(&plan)?;
    open_pull_request(api, submission, &plan).await
}

/// Submits the plugin packaged and committed in the registry clone: a new
/// branch (in the user's fork, or in the official repository for its owner
/// and collaborators) and a pull request against `plugin-registry`. Never
/// pushes to `plugin-registry`, `master` or `main`.
pub async fn run_automatic_submit(
    token: &str,
    submission: &Submission<'_>,
) -> anyhow::Result<String> {
    let api = Http {
        client: crate::update::http::client(GITHUB_TIMEOUT)?,
        token: token.to_string(),
    };
    let temp_dir = crate::plugin::developer_tool::temp_registry_dir();
    // `push_branch` is synchronous: its non-Send git2 values never live
    // across an `.await`.
    submit_with(&api, submission, |plan| push_branch(&temp_dir, plan, token)).await
}

/// What to do by hand when no token was given, with the clone `temp_dir`
/// and the branch to create (localized).
pub fn manual_instructions(temp_dir: &std::path::Path, name: &str, version: &str) -> String {
    t("plugin_dev_no_token_inst")
        .replace("{dir}", &temp_dir.display().to_string())
        .replace("{branch}", &submission_branch(name, version))
}

#[cfg(test)]
mod tests;
