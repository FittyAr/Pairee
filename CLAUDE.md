# Pairee

All the project rules are in one file, shared by every agent. Edit that file,
not this one:

@.agents/AGENTS.md

## Claude Code only

- The skills are in `.agents/skills/`, which Claude Code does not load by
  itself: open the `SKILL.md` that section 6 names for the work at hand.
- Section 7 is the user's standing go-ahead to commit, push and clean up at
  the end of a task.
- Worktrees of this app live in `.claude/worktrees/` (ignored by Git): they
  count as worktrees to remove once their conversation is finished.
