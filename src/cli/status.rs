use super::{documents::DocumentAccess, print_json};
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
        writeln!(out, "No projects found.")?;
    }
    for (id, count) in counts {
        writeln!(out, "{count:>5}  {id}")?;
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
    let docs = documents.map_or_else(|| "Disabled".into(), |n| n.to_string());
    let storage = document_bytes.map_or_else(|| "Disabled".into(), size);
    writeln!(
        io::stdout().lock(),
        "Forgetmenot\n\n  Notes       {notes}\n  Documents   {docs}\n  Projects    {projects}\n  Sources     {sources}\n\nStorage\n  Notes       {}\n  Documents   {storage}",
        size(note_bytes)
    )?;
    Ok(())
}
