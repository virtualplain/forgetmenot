<h1 align="center">
  <a href="https://github.com/virtualplain"><img src="docs/assets/banner.svg" width="100%" alt="Forgetmenot by Virtual Plain"></a>
</h1>

**Save short notes and find them by meaning, offline.** Forgetmenot is a command-line tool for the times you remember a decision but forget the words you used to describe it.

The `fmn` executable includes both search models, their tokenizers and ONNX Runtime. Notes live in a local LanceDB database. After installation, you can disconnect before the first run.

[Install](#install) · [Quick start](#quick-start) · [Commands](#usage) · [Coding agents](#mcp) · [Note map](#visualise) · [Build from source](#build-from-source)

[![CI](https://github.com/virtualplain/forgetmenot/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/virtualplain/forgetmenot/actions/workflows/ci.yml) [![License: MIT or Apache 2.0](https://img.shields.io/badge/license-MIT%20or%20Apache%202.0-B4BDFF?labelColor=384550)](#license)

![Forgetmenot finds the SQLite decision by meaning, then reranks a project decision and a global release reminder together.](docs/assets/demo.gif)

The demo shows the 0.3.0 CLI. Add `--json` to `recall` before piping its output to `jq` with the current CLI.

## Install

On Apple Silicon macOS or x86-64 Linux, use [Homebrew](https://brew.sh/). This installs the [Forgetmenot formula](https://github.com/virtualplain/homebrew-tap/blob/main/Formula/forgetmenot.rb) from Virtual Plain’s tap.

```sh
brew install virtualplain/tap/forgetmenot
```

Run `fmn --version` to check the installation and `brew upgrade forgetmenot` to update. You can also [build from source](#build-from-source).

### Shell completions

Run `fmn --help` and check for `completions`. Version 0.3.0 predates this command. To try a local build, put its `target/release` directory first on your shell’s `PATH`.

Choose your shell below. Run the commands in your terminal for the current session, or add them to the indicated startup file for future sessions. Skip this step if your package manager already provides working completions.

**Zsh** — in `~/.zshrc`, after Homebrew’s `brew shellenv` or your shell framework loads. Skip the first two lines if your configuration already runs `compinit`.

```zsh
autoload -Uz compinit
compinit
eval "$(fmn completions zsh)"
```

**Bash** — in `~/.bashrc` or the file your interactive Bash session reads.

```bash
eval "$(fmn completions bash)"
```

**Fish** — in `~/.config/fish/config.fish`.

```fish
fmn completions fish | source
```

Type `fmn rec` and press Tab. Your shell should complete it to `fmn recall`. For Homebrew’s shell-wide setup, see [Homebrew shell completion](https://docs.brew.sh/Shell-Completion).

## Quick start

Save two notes, then ask a question that uses different words.

```sh
fmn remember "We chose SQLite so the app can run offline."
fmn remember "Backups run at midnight."
fmn recall "Why did we pick this database?"
```

`remember` stays quiet on success. With a fresh database, the SQLite note comes back first, even though neither note contains “database”.

```text
1. We chose SQLite so the app can run offline.
    just now

2. Backups run at midnight.
    just now
```

Use `fmn recall --json "Why did we pick this database?"` for the same matches with IDs, timestamps and scores.

```json
[
  {
    "id": "0692082f-fcac-42e0-9b12-17c15f6d6d2e",
    "text": "We chose SQLite so the app can run offline.",
    "created_at": "2026-12-19T15:28:51.736846Z",
    "cosine_distance": 0.37054455
  },
  {
    "id": "ff8633cb-aa16-448d-a825-1cc1c4baa990",
    "text": "Backups run at midnight.",
    "created_at": "2026-12-19T15:28:51.844719Z",
    "cosine_distance": 0.54107726
  }
]
```

Lower `cosine_distance` means a closer match. Add `--rerank` to re-score the closest 20 candidates. Each result then includes a `rerank_score`, with the highest score first.

## Features

- **Search** — [BGE small English v1.5](https://huggingface.co/BAAI/bge-small-en-v1.5) represents each note as a 384-dimensional vector. Optional reranking uses the [GTE ModernBERT Base INT8 cross-encoder](https://huggingface.co/Alibaba-NLP/gte-reranker-modernbert-base). See the [speed and accuracy comparison](docs/reranking-experiment.md).
- **Project memory** — Keep [project decisions and global preferences](#project-and-global-notes) separate. Link notes to a source or [store versioned Markdown](#fmn-owned-markdown).
- **Coding agents** — Use the JSON output in scripts or connect an agent through [MCP](#mcp).
- **Note map** — [Visualise](#visualise) your notes by similarity or creation time.

## Usage

Run `fmn` for examples or `fmn <command> --help` for options. Help and results use your terminal’s colours. Set `NO_COLOR=1` to disable styling, for example `NO_COLOR=1 fmn recall "backups"`. Piped output, JSON and raw Markdown stay plain.

Successful `remember`, `edit`, `forget` and `document delete` commands are silent. Errors go to standard error.

**Upgrading scripts from 0.3.0** — add `--json` to request machine-readable output, including in pipelines. `remember --json` returns an object with an `id` field. Edit and delete commands return the affected count. The JSON layouts of lists, search results and documents are unchanged. Use `fmn path notes` for the notes path alone. MCP responses are unchanged.

```sh
id=$(printf '%s' 'Coffee at noon' | fmn remember --json | jq -r .id)
fmn edit "$id" --text "Coffee at one"
fmn show "$id"
```

`list` shows the first eight characters of each note ID. Pass a unique prefix to `show`, `edit` or `forget`. If several IDs match, use `list --verbose` and copy a longer prefix. Add `--verbose` to `recall` for full IDs, sources, timestamps and scores.

| Command | What it does |
| --- | --- |
| `fmn remember <note>` | Save a note. Omit the argument to read piped text. |
| `fmn remember --source <uri> <note>` | Save a note with the URI of the text it came from. `recall --verbose` shows the source. |
| `fmn show <id>` | Show one note and its metadata. |
| `fmn edit <id> [--text <text>] [--project <id> \| --global] [--kind <kind>] [--source <uri>] [--work-item <id>]` | Edit text or metadata in place. Changing text refreshes its embedding. Use `--clear <field>` to remove a value. |
| `fmn forget --source <uri> [--project <id> \| --global]` | Delete notes with that source, optionally within a scope. |
| `fmn forget <id>` | Delete one note. `forget --id <id>` also works. |
| `fmn list [--source <id>] [--limit 20]` | Show saved notes, newest first. It runs no search and loads no model. |
| `fmn sources` | List sources and note counts, sorted by source. Also available as `list --sources`. |
| `fmn recall <query> [--limit 5]` | Show ranked matches. Choose a limit from 1 to 20. |
| `fmn recall --rerank <query>` | Rerank the nearest 20 candidates before printing. |
| `fmn projects` | List projects with saved notes and their note counts. |
| `fmn status` | Count notes, current documents, projects and sources. Show directory sizes including older revisions. |
| `fmn completions <shell>` | Generate a [shell completion script](#shell-completions). |
| `fmn path` | Show both database paths. Use `fmn path notes` or `fmn path documents` for one directory. |
| `fmn document --help` | List the commands for [versioned Markdown](#fmn-owned-markdown). |
| `fmn visualise [--port 8765]` | Serve a map of the notes at `http://127.0.0.1:8765`. |
| `fmn mcp [--port 8766]` | Serve the notes to coding agents over MCP at `http://127.0.0.1:8766/mcp`. |
| `fmn mcp --stdio` | Serve MCP on standard input and output, for agents that start the program. |

### Storage and limits

Run `fmn path` to see both directories. The defaults are `~/.config/forgetmenot/memories` and `~/.config/forgetmenot/documents` on macOS and Linux. A custom notes directory (`--db` or `FMN_DB`) keeps its own companion database at `<directory>.documents` unless you choose a documents path.

Upgrading from 0.3.0 leaves existing data in place. To keep using the old defaults, set `FMN_DB` to `$HOME/Library/Application Support/forgetmenot/memories` on macOS or `${XDG_DATA_HOME:-$HOME/.local/share}/forgetmenot/memories` on Linux. The old companion database will follow automatically.

Use the document or issue URI as `source`. Several notes can share a source. Reuse the same URI when refreshing notes. Forgetmenot preserves it, indexes it with a B-tree and returns it on recall. Existing source IDs still work.

Notes keep their exact text, including spaces and newlines. A note must contain at least one non-whitespace character and fit within 512 BGE tokens. Queries have the same limit, which includes the BGE retrieval instruction.

### Project and global notes

Choose a stable project ID and reuse it from every repository in the project. Use `--global` for notes that apply across projects. `remember`, `recall`, and `list` accept `--project` or `--global`, `--kind`, and `--work-item`. The note kinds are `decision`, `workflow`, `preference`, and `handoff`. You can leave kind empty for a general fact. Use the actual issue URL or a canonical ticket identifier for `--work-item`.

```sh
fmn remember --project notebook --kind decision --source https://example.org/notebook/plan.md "Validate the built archive before release."
fmn remember --global --kind preference "Use short commit messages that state facts."
fmn recall --project notebook --include-global "How should I prepare this release?"
```

After upgrading, restart MCP and keep your existing database path. Ordinary recall and listing still find existing notes. Use `fmn edit` to assign a project or global scope when you want an existing note to appear in scoped queries. Metadata edits preserve the note ID and embedding.

### FMN-owned Markdown

Use `doc` as shorthand for `document`. Reading a document prints its Markdown. Add `--json` to include metadata.

The optional documents database is created the first time you save an FMN-owned document. Set `--documents-db <path>` or `FMN_DOCUMENTS_DB` to choose a different location. Use `--no-documents` or `FMN_NO_DOCUMENTS=true` to disable document tools. Back up both directories to preserve FMN-owned Markdown and its searchable notes.

```sh
fmn document create --global --title "Release workflow" workflow.md
fmn document publish <id> --revision 1 workflow-notes.json
fmn document read <id> --revision 1
fmn document update <id> --revision 1 revised-workflow.md
fmn document list --global
```

`workflow-notes.json` is an array such as `[{"note":"Validate the built release archive.","kind":"workflow"}]`. Publish the complete set of notes for a document revision. A new revision keeps the previous set searchable until you publish its replacement. `recall --json` returns the `fmn://document/` source URI and `source_revision` so you can open the exact Markdown version behind a match.

For an individual note that links to the current document, use `remember --source <fmn-uri>` or set `source` in MCP `remember`. Publishing a new revision replaces the published set and keeps individual notes linked to the document.

Use `fmn document delete <id-or-uri>` or MCP `document_delete` to remove a document and all its revisions. FMN checks every scope in the selected notes database for linked notes before deleting. To remove the document and its notes, run `fmn forget --source <fmn-uri>` first. With `--json` or MCP, deletion returns `1` when it removes a document and `0` when the document is already absent. If several notes databases share one documents database, check each notes database for references before deleting.

### MCP

`fmn mcp` gives coding agents the same note operations as the CLI, including metadata edits. Text edits are available through the CLI. When documents are enabled, it also exposes `document_create`, `document_read`, `document_update`, `document_list`, `document_publish`, and `document_delete`. Pass `scope` as `{"type":"project","id":"notebook"}` or `{"type":"global"}`. HTTP uses one JSON-RPC request per `POST` to `/mcp`. Start the server with the same database settings as the CLI to share notes. For Claude Code, start the server in one terminal and register it in another.

```sh
fmn mcp
```

```sh
claude mcp add --transport http forgetmenot http://127.0.0.1:8766/mcp
```

To let the agent start the program instead, use stdio. The agent owns the process, and each agent gets its own models:

```sh
claude mcp add forgetmenot -- fmn mcp --stdio
```

The HTTP server listens on `127.0.0.1` only. It refuses requests that carry an `Origin` header or a `Host` header for another name. It handles one request at a time and loads the models on first use.

### Skills

The [`skills/`](skills/README.md) folder has four agent skills for recall, remembering, forgetting, and handoffs. Run `./skills/update.sh` from the repository root to install them in `~/.agents/skills/` and link them into `~/.claude/skills/` for Claude Code. [Install steps](skills/README.md#install)

### Visualise

```sh
fmn visualise
```

Open the printed address in a browser. Each note is a dot. The map view places similar notes close together, and the timeline view orders them by creation time. Point at a dot to read the note, or type a query to highlight the matches and their distances. The server only answers requests for `127.0.0.1` and `localhost`. Use `--port 0` to let the system pick a port.

## Uninstall

Run `fmn path` first if you need to locate your data. Uninstalling leaves your notes and any [Markdown database](#fmn-owned-markdown) on disk.

```sh
brew uninstall forgetmenot
```

If no other installed tools use the tap, you can remove it with `brew untap virtualplain/tap`.

## Build from source

You need Python 3, curl, and [rustup](https://rustup.rs/). The repository pins Rust 1.100.1.

- **macOS (Apple Silicon):** Xcode Command Line Tools (`xcode-select --install`). Use a native arm64 terminal.
- **Linux (x86-64):** a C/C++ toolchain and pkg-config.

```sh
python3 scripts/setup.py
cargo fetch --locked
cargo build --release --locked --offline --jobs 2
```

`scripts/setup.py` downloads and checks the pinned models, a static ONNX Runtime, and the Protocol Buffers compiler into `.assets/`. The build fails if that folder is empty. The first build compiles LanceDB from source, and `--jobs 2` keeps memory use reasonable on a laptop.

The executable is written to `target/release/fmn`. You can copy it to another machine with the same OS and architecture. It only needs a writable directory for the database.

## Testing

```sh
cargo test --locked --offline --jobs 2   # unit and integration tests
scripts/verify-offline.sh                # standalone check with networking blocked
```

The unit tests use fake stores and need no models. The integration tests in `tests/cli.rs` run the executable with the real models. They check `remember` and `recall`, persistence across separate processes, the token limit, the fixture rankings, and the `visualise` server. Add `--release` to reuse the release build; the integration tests then run about twice as fast.

`verify-offline.sh` copies the executable into a temporary workspace with a fresh home directory. It checks that the executable links only to system libraries, runs the model check, and reports rankings, latency, and peak memory for a 24-note fixture. On macOS it blocks networking with the macOS sandbox. On Linux it runs inside a Docker container with networking disabled.

To compare exact and reranked recall on 72 labelled notes and 36 queries:

```sh
python3 scripts/benchmark-reranking.py > /tmp/forgetmenot-reranking.json
```

To record the README demo with the release executable, install `jq`, `pyte` and `Pillow`. The recorder uses a temporary database and Menlo on macOS or JetBrains Mono or DejaVu Sans Mono on Linux. To use an installed build, pass `--fmn "$(command -v fmn)"`.

```sh
python3 scripts/record-demo.py
```

The [CI workflow](.github/workflows/ci.yml) checks formatting, runs clippy, and runs `cargo test` on Linux for each pull request. Pushes to `main` also build the release executable and run the offline check on Linux x86-64 and macOS arm64.

## Releasing

Releases are built on your own machines: an Apple Silicon Mac builds `aarch64-apple-darwin` and a Linux x86-64 machine builds `x86_64-unknown-linux-gnu`. Each machine needs the build tools above, the [GitHub CLI](https://cli.github.com/) logged in with `gh auth login`, and on Linux, Docker for the offline check.

1. Set `version` in `Cargo.toml`, commit, and push to `main`.
2. On the first machine, check out `main` and run:

   ```sh
   scripts/release.sh 0.2.0
   ```

   It tests, builds, verifies the executable offline, packages it into `dist/`, and uploads it to a draft `v0.2.0` release pinned to the current commit.
3. On the other machine, check out the same commit and run the same command. The script refuses to run on a different commit. Once both archives are attached, it publishes the release and creates the tag.

Add `--prerelease` on the first run to mark a pre-release. Add `--dist-only` to build the archive without touching GitHub. A failed run can be repeated; it replaces this machine's archive on the draft. Cargo reads `CARGO_BUILD_JOBS`, so set `CARGO_BUILD_JOBS=2` on a laptop to keep memory use down.

The [release workflow](.github/workflows/release.yml) runs the same script on GitHub Actions when minutes are available.

## How it works

```
src/
├── memory/            traits (Embedder, Reranker, NoteStore) and the Memory service
├── models/
│   ├── bge.rs         Embedder: BGE small English v1.5 on Candle
│   └── gte_rerank.rs  Reranker: GTE ModernBERT Base INT8 on ONNX Runtime
├── storage/
│   └── lance.rs       NoteStore: embedded LanceDB
└── cli/               commands, JSON output, and the visualise web page
tests/
└── cli.rs             integration tests that run the built executable
```

The `memory` module defines the traits and depends on nothing else. `models` and `storage` implement them, and `cli` wires them together. To swap a model or the database, add a type that implements the trait and change the type that `src/cli/mod.rs` creates.

Each note is stored with the name and revision of the model that embedded it. Recall only compares notes from the same model as the query, so changing the embedder never mixes incompatible vectors.

## Documentation

Reranking is opt-in. In the Apple Silicon comparison, GTE ranked 24 of 36 expected notes first, compared with 23 for exact cosine. The p95 latency was 430 ms with GTE and 70 ms with exact cosine. [Reranking experiment](docs/reranking-experiment.md)

- [Project plan](docs/plan.md): goals and open decisions
- [Proof of concept plan](docs/poc-plan.md)
- [POC results](docs/poc-results.md): ranks, latency, and memory on Linux and macOS
- [Reranking experiment](docs/reranking-experiment.md)

## Acknowledgements

Forgetmenot is built on Candle, Tokenizers, ort, and LanceDB. [Candle](https://github.com/huggingface/candle) · [Tokenizers](https://github.com/huggingface/tokenizers) · [ort](https://github.com/pykeio/ort) · [LanceDB](https://github.com/lancedb/lancedb)

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

The embedded models keep their own licences. [BGE model card](https://huggingface.co/BAAI/bge-small-en-v1.5) · [GTE model card](https://huggingface.co/Alibaba-NLP/gte-reranker-modernbert-base)
