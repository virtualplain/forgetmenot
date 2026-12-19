use crate::memory::{DocumentInfo, Match, Note, NoteMetadata, Scope, SourceCount};
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::io::{self, Write};

pub(super) fn scope(scope: &Scope) -> &str {
    match scope {
        Scope::Global => "global",
        Scope::Project { id } => id,
    }
}

fn age(time: DateTime<Utc>) -> String {
    let elapsed = (Utc::now() - time).num_seconds();
    for (seconds, unit) in [(86400, "day"), (3600, "hour"), (60, "minute")] {
        if elapsed >= seconds {
            let n = elapsed / seconds;
            return format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
        }
    }
    "just now".into()
}

fn details(
    out: &mut impl Write,
    meta: &NoteMetadata,
    time: DateTime<Utc>,
    verbose: bool,
) -> Result<()> {
    let mut parts = Vec::new();
    if let Some(s) = &meta.scope {
        parts.push(scope(s).to_owned());
    }
    if let Some(k) = meta.kind {
        parts.push(k.as_str().to_owned());
    }
    if let Some(item) = &meta.work_item {
        parts.push(item.clone());
    }
    parts.push(if verbose {
        time.to_rfc3339()
    } else {
        age(time)
    });
    writeln!(out, "    {}", parts.join(" · "))?;
    if verbose && let Some(source) = &meta.source {
        write!(out, "    {source}")?;
        if let Some(rev) = meta.source_revision {
            write!(out, " · revision {rev}")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

pub(super) fn notes(rows: &[Note], verbose: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        writeln!(out, "No notes found.")?;
    }
    for note in rows {
        let id = if verbose {
            &note.id
        } else {
            note.id.get(..8).unwrap_or(&note.id)
        };
        writeln!(out, "{id}  {}", note.text)?;
        if verbose {
            details(&mut out, &note.metadata, note.created_at, true)?;
        }
    }
    Ok(())
}

pub(super) fn matches(rows: &[Match], verbose: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        writeln!(out, "No notes found.")?;
    }
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
        }
        writeln!(out, "{}. {}", i + 1, row.text)?;
        details(&mut out, &row.metadata, row.created_at, verbose)?;
        if verbose {
            write!(
                out,
                "    {} · cosine distance {:.4}",
                row.id, row.cosine_distance
            )?;
            if let Some(score) = row.rerank_score {
                write!(out, " · rerank score {score:.4}")?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

pub(super) fn sources(rows: &[SourceCount]) -> Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        writeln!(out, "No sources found.")?;
    }
    for row in rows {
        writeln!(out, "{:>5}  {}", row.notes, row.source)?;
    }
    Ok(())
}

pub(super) fn document(info: &DocumentInfo) -> Result<()> {
    writeln!(
        io::stdout().lock(),
        "{} · {} · revision {}\n    {}",
        info.title,
        scope(&info.scope),
        info.revision,
        info.uri
    )?;
    Ok(())
}
