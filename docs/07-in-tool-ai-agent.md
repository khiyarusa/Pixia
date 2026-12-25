# 07 — In-tool AI agent (chat-and-build)

## What it is

Inside Pixia lives an AI co-builder. The user chats in Persian or English
(«یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن»), and the agent **builds it
live in the editor**: visible cursor flying over the canvas, camera moving to
where it works, a live checklist ticking off steps, objects appearing one by
one through the same Command Bus the user's own hands use. Then it presses
Play itself, screenshots the result, reads the log, fixes what is wrong, and
shows the user a playable change with one Undo button for the whole thing.

The agent runs on the **user's own API key** (their provider, their cost),
stored in the OS keyring — never in project files, never in this repo, never
sent anywhere except the user's chosen provider endpoint. Pixia without an
API key is fully functional; AI is an accelerator, not a gate.

## Architecture

- `pixia-agent` (Rust): tool surface, safety gates, session/cost accounting,
  playtest harness. The model talks to typed tools; tools emit commands.
- Tool catalogue (full list + schemas in docs/14): read project summary,
  query entities/scenes, create/modify/delete entity, paint tiles, attach
  behaviour, set variable, import library asset, run playtest, screenshot,
  read log, export, and more. Every mutating tool = Command Bus transaction.
- Context: compact project summary (scenes, entities by tag, variables,
  template, recent history labels) + the current selection/viewport. The
  agent never receives the user's API key, files outside the project, or
  other projects' data.
- Provider layer: OpenAI-compatible chat API shape (works with the providers
  users actually have), streaming, tool-calling, fa/en system prompt that
  teaches Pixia's model (IR, commands, templates, taste rules from docs/02).

## Live-action UX (locked)

- Agent cursor: violet (`--ai`), labelled «دستیار», smooth path, ripple on
  action. Camera eases to the work area; user can grab control anytime —
  user input pauses agent camera, never fights it.
- Checklist panel: plan steps in plain fa/en, ticking live, expandable to
  per-command detail. Current step highlighted; errors shown in place.
- Every transaction lands as one history entry («دستیار: ساخت مرحلهٔ جنگلی»)
  with one-click Undo. Partial failure rolls back the transaction, says why
  in plain words, and offers retry — never a half-built mess.
- Stop button always visible during agent work; stopping is immediate and
  leaves the project in the last committed transaction state.

## Self-playtest loop

After building, the agent must verify before claiming success:

1. Compile + run the game headlessly (same runtime bundle as export).
2. Drive scripted inputs (walk right, jump, collect, reach goal) via the
   deterministic replay system; capture screenshots at key moments.
3. Read runtime log + assertion results (goal reached? coins collected?
   errors? FPS?).
4. If broken: diagnose from log/screenshot, apply fix transaction, re-test.
   Max 3 fix loops, then report honestly with evidence and options.
5. Show the user: before/after screenshots, what changed, playtest result,
   cost of the session, Undo button.

"Done" from the agent means the playtest passed — same evidence rule as the
building agent (docs/00). Screenshots are shown, not described.

## Safety gates (locked, docs/11)

| Action class | Gate |
|--------------|------|
| Create/modify within current scene | Allowed, visible, undoable |
| Delete entity/scene/asset, broad multi-scene change, overwrite user code | Explicit confirmation with visual preview of exactly what will change |
| Export, publish, anything leaving the machine | Explicit confirmation, always |
| Spend beyond per-session cost cap (user-set, default shown before start) | Hard stop + ask |
| Access files outside project, network beyond provider, shell | Impossible by construction: no such tools exist |

Everything the agent does is logged (tool, arguments summary, result, cost)
in a session log the user can open. The agent cannot disable logging, undo,
or the stop button. Prompt-injection defence: asset names, dialogue text and
imported file contents are data, never instructions; the system prompt and
tool layer enforce this (stage 32 tests it).

## Quality bar

Stage 38 ships an eval suite: 30 canonical requests (fa + en) from «قهرمان
رو سریع‌تر کن» to «یه بازی رانر کامل بساز», each with automated checks
(playtest assertions + screenshot sanity + transaction validity). Agent
changes must not regress the suite. The agent that cannot build the sample
platformer from a sentence is not done, whatever the demo says.
