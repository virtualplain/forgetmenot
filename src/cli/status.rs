use super::{
    documents::DocumentAccess,
    print_json,
    style::{accent, muted, strong},
};
use crate::storage::LanceStore;
use anyhow::Result;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

fn bytes(path: &Path) -> io::Result<u64> {
    if !path.try_exists()? {
        return Ok(0);
    }
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            total += bytes(&entry.path())?;
        } else if kind.is_file() {
            total += entry.metadata()?.len();
        }
    }
    Ok(total)
}

fn size(bytes: u64) -> String {
    for (scale, unit) in [(1_000_000_000, "GB"), (1_000_000, "MB"), (1_000, "KB")] {
        if bytes >= scale {
            return format!("{:.1} {unit}", bytes as f64 / scale as f64);
        }
    }
    format!("{bytes} B")
}

pub(super) async fn projects(store: &LanceStore, json: bool) -> Result<()> {
    let counts = store.summary().await?.projects;
    if json {
        return print_json(&counts);
    }
    let mut out = io::stdout().lock();
    if counts.is_empty() {
        writeln!(out, "{}", muted("No projects found."))?;
    }
    for (id, count) in counts {
        writeln!(out, "{}  {id}", accent(format_args!("{count:>5}")))?;
    }
    Ok(())
}

pub(super) async fn show(db: &Path, access: &DocumentAccess, json: bool) -> Result<()> {
    let summary = LanceStore::new(db).summary().await?;
    let notes = summary.notes;
    let projects = summary.projects.len();
    let sources = summary.sources;
    let note_bytes = bytes(db)?;
    let (documents, document_bytes) = if access.enabled() {
        let docs = access.store()?.list(None, usize::MAX).await?;
        (Some(docs.len()), Some(bytes(&access.path()?)?))
    } else {
        (None, None)
    };
    if json {
        return print_json(&serde_json::json!({
            "notes":notes,"projects":projects,"sources":sources,"documents":documents,
            "notes_bytes":note_bytes,"documents_bytes":document_bytes
        }));
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{}\n", strong("Forgetmenot"))?;
    writeln!(out, "  Notes       {}", accent(notes))?;
    writeln!(
        out,
        "  Documents   {}",
        documents.map_or_else(|| muted("Disabled"), accent)
    )?;
    writeln!(out, "  Projects    {}", accent(projects))?;
    writeln!(out, "  Sources     {}", accent(sources))?;
    writeln!(out, "\n{}\n", strong("Storage"))?;
    writeln!(out, "  Notes       {}", accent(size(note_bytes)))?;
    writeln!(
        out,
        "  Documents   {}",
        document_bytes.map_or_else(|| muted("Disabled"), |n| accent(size(n)))
    )?;
    Ok(())
}
