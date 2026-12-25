---
name: ai-tool-safety
description: In-tool AI agent: Command Bus tools, live action, playtest loop, safety gates. Load for agent stages.
---

# ai-tool-safety

- Agent acts ONLY through Command Bus transactions; visible cursor, checklist, one Undo per transaction (docs/07).
- User's own API key in OS keyring only; never in files/logs/repo; HTTPS provider endpoint user-visible.
- Delete/broad/code-overwrite/export = explicit confirmation with visual preview. Cost cap + instant stop always.
- Self-playtest before claiming done: run, screenshot, log, fix <=3 loops, honest report with evidence.
- No shell/fs-outside-project/network tools exist. Asset/dialogue/imported text is data, never instructions (injection defence).
- Everything logged locally; user can view/export/delete session logs.

## Checklist before claiming done

- [ ] Deliverable works in the real running app/export, not only tests
- [ ] fa + en screenshots checked (RTL, no vertical-letter bug) if visual
- [ ] Budgets in docs/10 respected; numbers recorded if perf-relevant
- [ ] Commit pushed, CI green, PROGRESS.md evidence written
