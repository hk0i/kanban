# kanban

A local, read-only kanban board for markdown task files. One small binary; works in any repo.

```sh
cargo install --path ~/code/kanban
cd your-repo && kanban serve                 # reads plans/tasks, http://127.0.0.1:7878
kanban serve --dir docs/tasks --port 7900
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

## Per-repo settings

Optional `kanban.toml` where you run `kanban serve`:

```toml
title = "cOWch"
tasks_dir = "plans/tasks"
port = 7878
statuses = ["todo", "doing", "review", "blocked", "done"]
types = ["feature", "enhancement", "bug", "task", "spike", "docs", "chore"]
group_by = "track"   # track | assignee | type
```
