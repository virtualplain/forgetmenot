---
name: forgetmenot-remember
description: Save a durable fact, decision, or user preference to Forgetmenot memory so that later sessions can find it. Use when the user states a preference, when you make or learn a lasting decision, or when you find a non-obvious fact that is not in the code.
---

# Remember a note

Use `remember` to save a short note. A later session finds it by meaning with `recall`.

## What to save

Save facts that stay true and that a future session cannot get from the code or from `git log`:

- User preferences and working style ("The user wants small commits with no co-author line.")
- Decisions and the reason for them ("We use exact cosine search, not reranking, because reranking adds 360 ms.")
- Constraints from outside the repository (deadlines, other teams, hosted systems).
- Surprises: a trap, a failed approach, or a cause that took effort to find.

## What not to save

- Anything the code, tests, or documentation already show.
- Progress logs and to-do lists. Use the `forgetmenot-handoff` skill for session state.
- Secrets, tokens, passwords, and private personal data.
- Guesses. Save only what you have checked or what the user said.

## How to write a note

1. Write one fact per note. Search works best on one idea.
2. Make the note stand alone. Name the project, the tool, and the subject. Do not write "it" or "the bug" without saying what it is.
3. State the reason with the fact. A fact with no reason is hard to apply later.
4. Use plain, complete sentences. Keep the note under about 100 words. The hard limit is 512 tokens.
5. Use absolute dates ("2026-12-06"), not "yesterday".

Good: `Forgetmenot: the MCP HTTP server handles one request at a time, so a slow rerank call blocks other agents. Use stdio when several agents share a database.`

Bad: `Fixed the thing with the server.`

## Save an individual note

1. Run `recall` first with the same idea. If a note already says it, do not save it again. If the old note is wrong, replace it (see `forgetmenot-forget`).
2. Use the `remember` tool of the `forgetmenot` MCP server. If the tools are not available, run `fmn remember "<note>"`.
3. Use the project's existing ID for `scope: {"type":"project","id":"<project>"}`. Use `scope: {"type":"global"}` only when the note applies across the user's projects. For the CLI, use `--project <id>` or `--global`.
4. Set `kind` to `decision`, `workflow`, `preference`, or `handoff` when useful. Leave it empty for a general fact. Use `work_item` for an exact issue URL or a canonical ticket ID used by the project.
5. When the note comes from a document or issue, pass its actual URI to `remember` as `source`. Prefer a stable repository URL for tracked Markdown and a `file://` URI for a local-only file. For an individual note about an FMN-owned document, pass its `fmn://document/<id>` URI the same way. That link opens the current document revision. Use `--source <uri>` in the CLI.
6. Keep the returned ID if you may need to edit or delete the note. Tell the user in one short line what you saved.

## Publish notes for an FMN-owned document

1. Save the Markdown with `document_create` or `document_update`. When updating, pass the current revision and use the new revision returned by the tool.
2. Use `document_publish` with `id` set to the returned document ID or URI, `revision` set to the returned revision, and `notes` set to the complete set for that revision. Each item has `note` and may have `kind` and `work_item`. FMN sets each note's scope, source URI, and source revision from the document.
3. Publish again after saving a new revision to replace the previous published set. Individual notes saved with `remember` keep their own IDs and source links.
