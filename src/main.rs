use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{DateTime, Local, NaiveDate};
use clap::{Parser, ValueEnum};
use ignore::WalkBuilder;

#[derive(Parser, Debug)]
#[command(author, version, about = "Organize files by creation date", long_about = None)]
struct Args {
    /// Directory to organize
    #[arg(default_value = ".")]
    input: PathBuf,

    /// Only print planned moves without applying them
    #[arg(long)]
    dry_run: bool,

    /// Include hidden files (dotfiles)
    #[arg(long)]
    include_hidden: bool,

    /// Skip subdirectories (default is recursive)
    #[arg(long)]
    no_recursive: bool,

    /// How to group files (yyyy, yyyy-mm, or yyyy-mm-dd)
    #[arg(long, value_enum, default_value_t = GroupMode::YearMonthDay)]
    group: GroupMode,
}

#[derive(Debug)]
struct WorkItem {
    source: PathBuf,
    destination: PathBuf,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum)]
enum GroupMode {
    #[value(name = "yyyy")]
    Year,
    #[value(name = "yyyy-mm")]
    YearMonth,
    #[value(name = "yyyy-mm-dd")]
    YearMonthDay,
}

impl GroupMode {
    fn folder_name(self, date: NaiveDate) -> String {
        match self {
            GroupMode::Year => date.format("%Y").to_string(),
            GroupMode::YearMonth => date.format("%Y-%m").to_string(),
            GroupMode::YearMonthDay => date.format("%Y-%m-%d").to_string(),
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    let base = args
        .input
        .canonicalize()
        .with_context(|| format!("Failed to resolve path {:?}", args.input))?;

    let work = gather_work(&base, args.include_hidden, !args.no_recursive, args.group)?;

    if work.is_empty() {
        println!("No files found to organize");
        return Ok(());
    }

    for item in work {
        if args.dry_run {
            println!(
                "Would move {:?} -> {:?}",
                item.source.strip_prefix(&base).unwrap_or(&item.source),
                item.destination
                    .strip_prefix(&base)
                    .unwrap_or(&item.destination)
            );
            continue;
        }

        if let Some(parent) = item.destination.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory {:?}", parent))?;
        }

        fs::rename(&item.source, &item.destination).with_context(|| {
            format!("Failed to move {:?} to {:?}", item.source, item.destination)
        })?;
    }

    Ok(())
}

fn gather_work(
    base: &Path,
    include_hidden: bool,
    recursive: bool,
    group: GroupMode,
) -> Result<Vec<WorkItem>> {
    let mut builder = WalkBuilder::new(base);
    builder.hidden(!include_hidden);
    builder.git_ignore(false);
    builder.git_exclude(false);
    builder.git_global(false);
    if !recursive {
        builder.max_depth(Some(1));
    }

    let mut items = Vec::new();
    for entry in builder.build() {
        let entry = entry?;
        let path = entry.path().to_path_buf();
        if path.is_dir() {
            continue;
        }
        if path.parent() == Some(base)
            && path
                .file_name()
                .map(|f| f.to_string_lossy().starts_with('.'))
                .unwrap_or(false)
            && !include_hidden
        {
            continue;
        }

        let date = creation_date(&path)
            .with_context(|| format!("Failed to determine creation date for {:?}", path))?;
        let folder_name = group.folder_name(date);
        let destination = base.join(folder_name).join(
            path.file_name()
                .ok_or_else(|| anyhow::anyhow!("File without name: {:?}", path))?,
        );
        if destination == path {
            continue;
        }
        items.push(WorkItem {
            source: path,
            destination,
        });
    }

    Ok(items)
}

fn creation_date(path: &Path) -> Result<NaiveDate> {
    let metadata = fs::metadata(path)?;
    let created = metadata
        .created()
        .or_else(|_| metadata.modified())
        .or_else(|_| metadata.accessed())?;

    let datetime: DateTime<Local> = created.into();
    Ok(datetime.date_naive())
}
