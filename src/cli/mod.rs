mod check;
mod display;
mod documents;
mod mcp;
mod notes;
mod serve;
mod status;

use std::{
    io::{self, Write},
    path::PathBuf,
};

use crate::{
    memory::{self, Embedder, Match, Memory, NoteFilter, NoteStore},
    models::{Bge, GteRerank},
    storage::LanceStore,
};
use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use documents::{DocumentAction, DocumentOptions};
use notes::{FilterArgs, MetadataField, NoteFields, ScopeArgs, non_blank};

const DISPLAY_LIMIT: usize = 5;
const LIST_LIMIT: usize = 20;

#[derive(Parser)]
#[command(name = "fmn", version, about)]
struct Cli {
    /// Local directory for the embedded LanceDB store.
    /// [default: ~/.config/forgetmenot/memories]
    #[arg(long, global = true, env = "FMN_DB")]
    db: Option<PathBuf>,
    /// Print machine-readable JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(flatten)]
    documents: DocumentOptions,
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Database {
    Notes,
    Documents,
}

#[derive(Subcommand)]
enum Command {
    /// Generate shell completions for Bash, Zsh, Fish and other shells.
    Completions { shell: clap_complete::Shell },
    /// Save a note from an argument or standard input.
    Remember {
        #[command(flatten)]
        fields: NoteFields,
        note: Option<String>,
    },
    /// Show a note and its metadata by ID or unique prefix.
    Show {
        #[arg(value_parser=non_blank)]
        id: String,
    },
    /// Edit a note's text or metadata in place.
    Edit {
        id: String,
        /// Replace the note text and update its search embedding.
        #[arg(long)]
        text: Option<String>,
        #[command(flatten)]
        fields: NoteFields,
        /// Clear a field. Repeat to clear multiple fields.
        #[arg(long, value_enum)]
        clear: Vec<MetadataField>,
    },
    /// Delete notes by source or by ID.
    Forget {
        /// Delete every note saved with this source.
        #[arg(long, value_parser = non_blank, required_unless_present_any = ["id","prefix"], conflicts_with_all = ["id","prefix"])]
        source: Option<String>,
        /// Note ID or unique prefix.
        #[arg(value_parser=non_blank,conflicts_with="id",value_name="ID")]
        prefix: Option<String>,
        /// Delete the note with this ID.
        #[arg(long, value_parser = non_blank)]
        id: Option<String>,
        #[command(flatten)]
        scope: ScopeArgs,
    },
    /// Count saved notes, documents, projects and sources and show storage use.
    Status,
    /// List projects and their note counts.
    Projects,
    /// List distinct sources and their note counts.
    Sources,
    /// List saved notes, newest first, or list the distinct sources.
    List {
        /// Include full IDs, timestamps and metadata.
        #[arg(short, long)]
        verbose: bool,
        /// Only list notes saved with this source.
        #[arg(long, value_parser = non_blank, conflicts_with = "sources")]
        source: Option<String>,
        #[command(flatten)]
        filter: FilterArgs,
        /// The most notes to list.
        #[arg(long, default_value_t = LIST_LIMIT, conflicts_with = "sources")]
        limit: usize,
        /// List each distinct source with its note count instead of notes.
        #[arg(long, conflicts_with_all = ["project", "global_scope", "kind", "work_item", "include_global"])]
        sources: bool,
    },
    /// Find notes related to the query.
    Recall {
        /// Include IDs, timestamps, sources and scores.
        #[arg(short, long)]
        verbose: bool,
        /// Maximum results from the 20 search candidates.
        #[arg(long,default_value_t=DISPLAY_LIMIT as u32,value_parser=clap::value_parser!(u32).range(1..=20))]
        limit: u32,
        /// Rerank the nearest 20 candidates with GTE ModernBERT Base INT8.
        #[arg(long)]
        rerank: bool,
        #[command(flatten)]
        filter: FilterArgs,
        query: String,
    },
    /// Save, read, list, and publish notes for FMN-owned Markdown documents.
    #[command(subcommand, visible_alias = "doc")]
    Document(DocumentAction),
    /// Serve a local web page that draws the notes.
    Visualise {
        /// Port on 127.0.0.1. Use 0 to let the system choose.
        #[arg(long, default_value_t = 8765)]
        port: u16,
    },
    /// Serve the notes to coding agents over MCP at http://127.0.0.1:<port>/mcp.
    Mcp {
        /// Port on 127.0.0.1. Use 0 to let the system choose.
        #[arg(long, default_value_t = 8766, conflicts_with = "stdio")]
        port: u16,
        /// Talk MCP on standard input and output instead of HTTP.
        #[arg(long)]
        stdio: bool,
    },
    /// Show both database paths or print one directory.
    Path { database: Option<Database> },
    #[command(hide = true)]
    ModelCheck,
    #[command(hide = true)]
    Candidates {
        #[arg(long)]
        rerank: bool,
        query: String,
    },
}

/// The store location when `--db` and `FMN_DB` are not set.
fn default_db() -> Result<PathBuf> {
    let data = dirs::home_dir()
        .context("find the home directory. Use --db to choose one")?
        .join(".config");
    Ok(data.join("forgetmenot").join("memories"))
}

pub async fn run() -> Result<()> {
    if std::env::args_os().len() == 1 {
        println!(
            "Forgetmenot — save notes and find them by meaning.\n\n  fmn remember \"Backups run at midnight.\"\n  fmn recall \"When do backups run?\"\n  fmn list\n  fmn path\n\nRun fmn --help for all commands."
        );
        return Ok(());
    }
    let cli = Cli::parse();
    if let Command::Completions { shell } = cli.command {
        clap_complete::generate(shell, &mut Cli::command(), "fmn", &mut io::stdout().lock());
        return Ok(());
    }
    let default_notes = cli.db.is_none();
    let db = match cli.db {
        Some(db) => db,
        None => default_db()?,
    };
    let documents = cli.documents.access(&db, default_notes);
    if let Command::Path { database } = cli.command {
        let notes = documents::database_path(&db)?;
        let docs = (documents.enabled() && !matches!(database, Some(Database::Notes)))
            .then(|| documents.path())
            .transpose()?;
        let single = match database {
            Some(Database::Notes) => Some(&notes),
            Some(Database::Documents) => {
                Some(docs.as_ref().context("FMN-owned documents are disabled")?)
            }
            None => None,
        };
        if let Some(path) = single {
            if cli.json {
                return print_json(path);
            }
            writeln!(io::stdout().lock(), "{}", path.display())?;
        } else if cli.json {
            return print_json(&serde_json::json!({"notes": notes, "documents": docs}));
        } else {
            writeln!(
                io::stdout().lock(),
                "Notes       {}\nDocuments   {}",
                notes.display(),
                docs.map_or_else(|| "Disabled".into(), |path| path.display().to_string())
            )?;
        }
        return Ok(());
    }
    if let Command::Mcp { port, stdio } = cli.command {
        return if stdio {
            mcp::stdio(db, documents).await
        } else {
            mcp::run(db, documents, port).await
        };
    }
    if let Command::Document(action) = cli.command {
        return action.run(documents, db, cli.json).await;
    }
    let store = LanceStore::new(&db);
    match cli.command {
        Command::Remember { fields, note } => {
            use std::io::{IsTerminal, Read};
            let note = match note {
                Some(text) if text != "-" => text,
                None if io::stdin().is_terminal() => {
                    anyhow::bail!("give a note or pipe text to remember")
                }
                _ => {
                    let mut text = String::new();
                    io::stdin().read_to_string(&mut text)?;
                    text.trim_end_matches(['\r', '\n']).to_owned()
                }
            };
            let id = Memory::new(Bge::load()?, store)
                .remember(&note, fields.metadata())
                .await?;
            if cli.json {
                print_json(&serde_json::json!({"id":id}))?;
            }
        }
        Command::Show { id } => {
            let note = store.lookup(&id).await?;
            if cli.json {
                print_json(&note)?;
            } else {
                display::notes(&[note], true)?;
            }
        }
        Command::Edit {
            id,
            text,
            fields,
            clear,
        } => {
            let edit = fields.edit(&clear)?;
            let updated = if let Some(text) = text {
                let embedding = Bge::load()?.embed_note(&text)?;
                store.replace_text(&id, text, embedding, edit).await?
            } else {
                let id = resolve_id(&store, id).await?;
                store.edit(&id, edit).await?
            };
            if cli.json {
                print_json(&updated)?;
            }
        }
        Command::Forget {
            source,
            id,
            prefix,
            scope,
        } => {
            // Deleting needs no model, so skip loading BGE.
            let scope = scope.scope();
            let removed = match (source, id.or(prefix)) {
                (Some(source), _) => store.forget(&source, scope.as_ref()).await?,
                (None, Some(id)) => {
                    anyhow::ensure!(scope.is_none(), "scope requires a source");
                    store.forget_id(&resolve_id(&store, id).await?).await?
                }
                (None, None) => unreachable!("clap requires a target"),
            };
            if cli.json {
                print_json(&removed)?;
            }
        }
        Command::Projects => status::projects(&store, cli.json).await?,
        Command::Status => status::show(&db, &documents, cli.json).await?,
        Command::Sources => show_sources(&store, cli.json).await?,
        Command::List {
            verbose,
            source,
            filter,
            limit,
            sources,
        } => {
            // Listing needs no model, so skip loading BGE.
            if sources {
                show_sources(&store, cli.json).await?;
            } else {
                let rows = store.list(&filter.filter(source), limit).await?;
                if cli.json {
                    print_json(&rows)?;
                } else {
                    display::notes(&rows, verbose)?;
                }
            }
        }
        Command::Recall {
            verbose,
            limit,
            rerank,
            query,
            filter,
        } => {
            let mut matches = recall(
                &Memory::new(Bge::load()?, store),
                &query,
                &filter.filter(None),
                rerank,
            )
            .await?;
            matches.truncate(limit as usize);
            if cli.json {
                print_json(&matches)?;
            } else {
                display::matches(&matches, verbose)?;
            }
        }
        Command::Visualise { port } => serve::run(Memory::new(Bge::load()?, store), port).await?,
        Command::Completions { .. }
        | Command::Path { .. }
        | Command::Mcp { .. }
        | Command::Document(_) => {
            unreachable!("handled before the store opens")
        }
        Command::ModelCheck => print_json(&check::run(Bge::load()?, GteRerank::load)?)?,
        Command::Candidates { rerank, query } => {
            let memory = Memory::new(Bge::load()?, store);
            print_json(&recall(&memory, &query, &NoteFilter::default(), rerank).await?)?
        }
    }
    Ok(())
}

/// Finds candidates and, on request, reranks them. The reranker only loads
/// when there is something to rerank.
async fn recall(
    memory: &Memory<impl Embedder, impl NoteStore>,
    query: &str,
    filter: &NoteFilter,
    rerank: bool,
) -> Result<Vec<Match>> {
    let mut matches = memory.recall(query, filter).await?;
    if rerank && !matches.is_empty() {
        memory::rerank(&mut GteRerank::load()?, query, &mut matches)?;
    }
    Ok(matches)
}

async fn resolve_id(store: &LanceStore, id: String) -> Result<String> {
    if let Ok(uuid) = uuid::Uuid::parse_str(&id) {
        return Ok(uuid.to_string());
    }
    Ok(store.lookup(&id).await?.id)
}

async fn show_sources(store: &impl NoteStore, json: bool) -> Result<()> {
    let rows = store.sources().await?;
    if json {
        print_json(&rows)
    } else {
        display::sources(&rows)
    }
}

fn print_json(value: &impl serde::Serialize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, value)?;
    writeln!(out)?;
    Ok(())
}
