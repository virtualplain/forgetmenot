use super::style::{accent, muted, strong};
use crate::memory::{DocumentInfo, Match, Note, NoteMetadata, Scope, SourceCount};
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::io::{self, Write};

pub(super) fn quick_start() -> Result<()> {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{} — save notes and find them by meaning.\n",
        strong("Forgetmenot")
    )?;
    writeln!(
        out,
        "  {} \"Backups run at midnight.\"",
        accent("fmn remember")
    )?;
    writeln!(out, "  {} \"When do backups run?\"", accent("fmn recall"))?;
    writeln!(out, "  {}", accent("fmn list"))?;
    writeln!(out, "  {}", accent("fmn path"))?;
    writeln!(out, "\nRun {} for all commands.", accent("fmn --help"))?;
    Ok(())
}

fn scope(scope: &Scope) -> &str {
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
        parts.push(accent(scope(s)));
    }
    if let Some(k) = meta.kind {
        parts.push(strong(k.as_str()));
    }
    if let Some(item) = &meta.work_item {
        parts.push(item.clone());
    }
    parts.push(muted(if verbose {
        time.to_rfc3339()
    } else {
        age(time)
    }));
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
        writeln!(out, "{}", muted("No notes found."))?;
    }
    for note in rows {
        let id = if verbose {
            &note.id
        } else {
            note.id.get(..8).unwrap_or(&note.id)
        };
        writeln!(out, "{}  {}", accent(id), note.text)?;
        if verbose {
            details(&mut out, &note.metadata, note.created_at, true)?;
        }
    }
    Ok(())
}

pub(super) fn matches(rows: &[Match], verbose: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        writeln!(out, "{}", muted("No notes found."))?;
    }
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
        }
        writeln!(out, "{} {}", accent(format_args!("{}.", i + 1)), row.text)?;
        details(&mut out, &row.metadata, row.created_at, verbose)?;
        if verbose {
            write!(
                out,
                "    {} · {}",
                accent(&row.id),
                muted(format_args!("cosine distance {:.4}", row.cosine_distance))
            )?;
            if let Some(score) = row.rerank_score {
                write!(out, " · {}", muted(format_args!("rerank score {score:.4}")))?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

pub(super) fn sources(rows: &[SourceCount]) -> Result<()> {
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        writeln!(out, "{}", muted("No sources found."))?;
    }
    for row in rows {
        writeln!(
            out,
            "{}  {}",
            accent(format_args!("{:>5}", row.notes)),
            row.source
        )?;
    }
    Ok(())
}

pub(super) fn document(info: &DocumentInfo) -> Result<()> {
    writeln!(
        io::stdout().lock(),
        "{} · {} · revision {}\n    {}",
        strong(&info.title),
        accent(scope(&info.scope)),
        info.revision,
        muted(&info.uri)
    )?;
    Ok(())
}
