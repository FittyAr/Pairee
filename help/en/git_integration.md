# Git Integration Reference Manual

Pairee features a fully integrated Git dashboard that allows you to monitor and manage your repository's state directly within the terminal UI. It leverages native libgit2 to provide fast, safe, and asynchronous repository operations.

---

## 1. Opening the Git Dashboard & Menu Actions

### 1.1 Dashboard Shortcut
* **Hotkey Shortcut:** Press **`Ctrl+Alt+G`** (`Alt+G` in the Standard preset, also `Space g g` in Neovim) while inside any directory that belongs to a Git repository.
* **Top Menu:** Select **`Left`** (or **`Right`**) -> **`Git panel`**.
* The panel opens immediately and reads the repository in the background: the title shows "⟳ Loading…" until status, log, branches, stashes and tags arrive. After an operation (stage, commit, checkout, fetch…) and when you refresh the panel (`F5`, or `r` on the Status, Stash and Tags tabs; on the Log tab `r` reverts a commit and on the Branches tab it renames a branch) the panel keeps its current contents while it is reloaded. Older commits are fetched in the background as you scroll down the Log tab.
* Local operations (stage, unstage, discard, add to `.gitignore`, diffs, commit, stash, branch, tag, checkout, merge, rebase, reset, cherry-pick, revert, remotes) also run in the background: the title shows "⟳ Working…" meanwhile, a second operation waits until the first one ends, and a failure opens an error message over the panel (`Esc` returns to it).

### 1.2 Repository Management from Explorer
* **Init Git repository (`GitInit`):** When in a non-repository directory, the panel menu offers **`Init Git repository`** to initialize a new Git repository at the current directory path.
* **Clone repository (`GitClone`):** Available from the panel menu (**`Clone repository...`**). Prompts for a remote repository URL (HTTPS or SSH) and an optional target directory name.
* **Auto-detection:** Pairee detects the repository of each local directory as you browse (branch in the panel title, status badges).

### 1.3 Explorer Panel Visual Cues
* **Panel Title Indicator:** The active Git branch (e.g. `[git: main]`, `[git: feature/xyz]`, or `[git: (detached HEAD)]`) is displayed in the panel header.
* **File Status Badges & Colors:** Files with working tree changes are decorated with visual badges and colors:
  - `[M]` (Yellow): Modified file.
  - `[A]` (Green): Added / staged file.
  - `[?]` (Magenta): Untracked file.
  - `[D]` (Red): Deleted file.
  - `[!]` (Light Red): Conflicted file.

---

## 2. Interactive Git Dashboard Tabs

The Git dashboard popup features five distinct tabs. Use the **`Tab`** or **`Shift+Tab`** keys to cycle between them.

### 2.1 Status Tab (Pestaña de Estado)
Displays all changed, staged, unstaged, and conflicted files in your working directory.
* **File Status Indicators:**
  - `[staged]`: Staged changes in the index ready to be committed.
  - `[staged+]`: File has staged changes and additional unstaged modifications in the working tree.
  - `M` (Modified), `A` (Added), `D` (Deleted), `?` (Untracked), `R` (Renamed), `!` (Conflicted).
* **Keyboard Commands:**
  - **`Space`**: Toggles staging for the selected file (stages unstaged files, unstages staged files).
  - **`a`**: Stages all changed and untracked files (`git add -A`).
  - **`A`**: Unstages all files from the index.
  - **`x` / `Delete`**: Discards working tree changes in the selected file (prompts for confirmation).
  - **`i`**: Appends the selected file or pattern to `.gitignore`.
  - **`c`** (Commit): Opens the Commit dialog to commit staged changes.
    - Inside commit dialog: **`Ctrl+A`** toggles **Amend** (`--amend`) to revise the previous commit.
  - **`d`**: Opens the Git Diff viewer to inspect changes in the selected file.
  - **`s`**: Saves current changes to the stash stack (prompts for optional message, **`Ctrl+U`** toggles untracked files).
  - **`X`**: Aborts the merge, cherry-pick or revert in progress (with confirmation): the files it changed go back to HEAD, your other local changes stay.
  - **`f` / `l` / `u`**: Fetch, Pull, or Push remote synchronization.
  - **`Esc`**: Closes the Git dashboard.

### 2.2 Log Tab (Historial)
Displays commit history of the active branch with incremental pagination and continuous scrolling. `v` on the Branches or Tags tab shows the history of that branch (local or remote) or tag here instead, with its name in the tab (`Log: feature`), so its commits can be inspected and cherry-picked onto the current branch; `v` on this tab goes back to the current branch. A refresh keeps the branch shown.
* **Displayed Metadata Columns:**
  - **Commit Hash:** Shortened 7-character identifier.
  - **Date:** Commit timestamp formatted as `YYYY-MM-DD`.
  - **Author:** Author name.
  - **Branches and tags:** The names pointing at the commit, as `git log --decorate` shows them: `(HEAD, main, origin/main, tag: v1.0)` before the message (*Show branches and tags in the log*, on by default).
  - **Message:** First line of the commit message.
  - **Graph** (optional, *Draw the commit graph in the log* in **Settings → Git**): a column per line of history before the hash, `●` for the commit and `│` for a line that goes on; a merge opens a column for the branch it joined.
* **Keyboard Commands:**
  - **`Enter`**: Checks out the selected commit in **detached HEAD** mode (with confirmation).
  - **`d`**: Opens the commit diff viewer showing changes introduced by the commit, after its hash, author, date and whole message as `git show` writes them (*Commit diff starts with author, date and message*, on by default).
  - **`b` / `n`**: Creates a new branch pointing to the selected commit.
  - **`t`**: Creates a new tag pointing to the selected commit.
  - **`c`**: Cherry-picks the selected commit onto the current branch (with confirmation).
  - **`r`**: Reverts the selected commit by creating an inverse commit (with confirmation).
  - **`y`**: Copies the full 40-character commit SHA to the system clipboard.
  - **`s`**: Soft Reset to the selected commit (keeps working tree and index).
  - **`x`**: Mixed Reset to the selected commit (resets index, keeps working tree).
  - **`h`**: Hard Reset to the selected commit (discards all changes; the confirmation warns that uncommitted changes to tracked files cannot be recovered).
  - **`v`**: While another branch or tag is shown, goes back to the history of the current branch.
  - **`Esc`**: Closes the Git dashboard.

### 2.3 Branches Tab (Ramas)
Lists all local branches and remote-tracking branches with ahead/behind commit counters.
* **Display Indicators:**
  - Current active branch is marked with `*` and highlighted.
  - Remote-tracking branches are labeled with `[remote]` in gray.
  - Ahead/behind indicators: `[↑X ↓Y]` shows commits ahead of and behind the configured upstream.
* **Keyboard Commands:**
  - **`Enter`**:
    - On a local branch: switches to that branch.
    - On a remote branch: checks out by automatically creating a local branch tracking the remote.
  - **`n`**: Creates a new branch from HEAD.
  - **`d` / `Delete`**: Deletes the selected branch (local branches and branches of any remote, with confirmation).
  - **`r`**: Renames the selected local branch.
  - **`b`**: Rebases the current branch onto the selected branch (with confirmation).
  - **`m`**: Merges the selected branch into the current branch (with confirmation).
  - **`R`**: Opens the **Remote Repositories** management dialog.
  - **`v`**: Shows the history of the selected branch on the Log tab (to cherry-pick from it).
  - **`Esc`**: Closes the Git dashboard.

### 2.4 Stash Tab (Pila de Stash)
Lists all stashed working directory states.
* **Keyboard Commands:**
  - **`Enter` / `a`**: Applies the selected stash entry to your working directory.
  - **`p`**: Pops the selected stash entry (applies changes and drops it from the stash stack).
  - **`d`**: Opens the Diff viewer to inspect changes stored in the stash entry.
  - **`Delete` / `x`**: Drops the selected stash entry from the stack (with confirmation).
  - **`C`**: Clears all stash entries from the stack (with confirmation).
  - **`Esc`**: Closes the Git dashboard.

### 2.5 Tags Tab (Etiquetas)
Lists all repository tags (both lightweight and annotated).
* **Displayed Metadata Columns:**
  - **Tag Name:** Tag reference name.
  - **Commit:** Target commit hash.
  - **Annotation:** Optional annotated tag message.
* **Keyboard Commands:**
  - **`Enter`**: Checks out the tag in detached HEAD mode (with confirmation).
  - **`n`**: Creates a new tag for the HEAD commit (prompts for tag name).
  - **`d` / `Delete`**: Deletes the selected tag (with confirmation).
  - **`u`**: Pushes all repository tags to the remote repository.
  - **`v`**: Shows the history up to the selected tag on the Log tab.
  - **`Esc`**: Closes the Git dashboard.

### 2.6 Merges, cherry-picks, reverts and conflicts
Like the Git command line, a merge (`m`), pull (`l`), cherry-pick (`c`) or revert (`r`) whose result is clean is committed at once: merges with Git's default message ("Merge branch ..."), cherry-picks with the original message and author, reverts with "Revert ...".

When the changes conflict, the operation stops half-way instead of being refused, exactly as `git merge` / `git pull` do:
* the conflicted files get conflict markers (`<<<<<<<`, `=======`, `>>>>>>>`) and are listed in a message and in the Status tab with `!`;
* the panel title shows **MERGING** (or **CHERRY-PICKING**, **REVERTING**) and the number of conflicts left;
* edit each file, then stage it with **`Space`** to mark it resolved; once none is left, **`c`** commits the result (a merge records both parents);
* **`X`** aborts instead and brings the repository back to where it was.

Local changes that the operation would overwrite still make it fail before anything changes.

---

## 3. Remote Operations & Authentication

### 3.1 Remote Synchronization
From any dashboard tab:
* **`f`**: Fetch updates from the upstream remote.
* **`l`**: Pull changes (fetch + merge/fast-forward) from the upstream remote branch; conflicts leave the merge in progress (see 2.6).
* **`u`**: Push local branch commits to the remote branch (automatically sets `--set-upstream` when needed). On the Tags tab `u` pushes the tags instead.

### 3.2 Multi-Remote Management Dialog (`R`)
Pressing **`R`** in the Branches tab opens the Remote Management dialog:
* View all configured remotes with their URL.
* **`a`**: Add a new remote (prompts for name and URL).
* **`d` / `Delete`**: Remove the selected remote (with confirmation).

### 3.3 Authentication Support
* **SSH Keys:** Automatically negotiates with active SSH agents, `~/.ssh/id_ed25519`, `~/.ssh/id_ecdsa`, and `~/.ssh/id_rsa`.
* **HTTPS:** Seamlessly interacts with system Git Credential Helpers (e.g. Git Credential Manager on Windows, macOS Keychain, and Linux libsecret).
