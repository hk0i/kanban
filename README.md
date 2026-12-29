# kanban

A local, read-only kanban board for markdown task files. One small binary; works in any repo.

```sh
cargo install --path ~/code/kanban
cd your-repo && kanban serve                 # reads plans/tasks, http://127.0.0.1:7878
kanban serve --dir ~/code/other-repo --port 7900   # --dir is the project folder
```

## Task files

One file per task. Only the YAML frontmatter is read; the body is yours.

```markdown
---
id: "0007"
title: Ledger crate
type: feature        # feature | enhancement | bug | task | spike | docs | chore
status: todo         # todo | doing | review | blocked | done
track: A
assignee: agent-a
branch: feat/ledger
depends_on: ["0002"]
tags: [ledger, storage]
---
## Goal
## Acceptance
## Log
```

Cards show "blocked by" while any `depends_on` task is not `done`. The page refreshes every 2 seconds.

Tasks are also read from each linked git worktree (`git worktree list`) at the same relative `tasks_dir`. A worktree's copy wins when its status is further along (todo < blocked < doing < review < done), and the card shows its branch. Tasks only in a worktree appear too.

## Per-repo settings

Optional `kanban.toml` in the project folder (`--dir`, default: current dir). `tasks_dir` is relative to that folder unless absolute; `kanban serve` exits if it does not exist.

```toml
title = "cOWch"
tasks_dir = "plans/tasks"
port = 7878
statuses = ["todo", "doing", "review", "blocked", "done"]
types = ["feature", "enhancement", "bug", "task", "spike", "docs", "chore"]
group_by = "track"   # track | assignee | type
```
