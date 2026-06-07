use std::io::{self, Write};

use anyhow::{Context, Result, bail};

use crate::cmd::{Cleanup, Run};
use crate::db::{Database, Rank};
use crate::error::BrokenPipeHandler;
use crate::util::{self, DAY};

impl Run for Cleanup {
    fn run(&self) -> Result<()> {
        // Safety: refuse to run without an explicit criterion, otherwise a stray
        // invocation could wipe the entire database.
        if self.threshold.is_none() && self.older_than.is_none() {
            bail!("specify at least one of --threshold or --older-than");
        }

        let now = util::current_time()?;
        let mut db = Database::open()?;

        let cutoff = self.older_than.map(|days| now.saturating_sub(days.saturating_mul(DAY)));

        // Collect owned paths so we don't hold an immutable borrow of the
        // database while mutating it below.
        let mut candidates: Vec<(String, Rank)> = db
            .dirs()
            .iter()
            .filter(|dir| {
                self.threshold.is_some_and(|threshold| dir.score(now) < threshold)
                    || cutoff.is_some_and(|cutoff| dir.last_accessed < cutoff)
            })
            .map(|dir| (dir.path.to_string(), dir.score(now)))
            .collect();
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));

        let stderr = &mut io::stderr();

        if candidates.is_empty() {
            writeln!(stderr, "navigator: no directories matched the cleanup criteria")
                .pipe_exit("stderr")?;
            return Ok(());
        }

        for (path, score) in &candidates {
            writeln!(stderr, "{score:>6.1}  {path}").pipe_exit("stderr")?;
        }

        if self.dry_run {
            writeln!(
                stderr,
                "\nnavigator: dry run, {} director{} would be removed",
                candidates.len(),
                if candidates.len() == 1 { "y" } else { "ies" },
            )
            .pipe_exit("stderr")?;
            return Ok(());
        }

        if !self.yes && !Self::confirm(candidates.len())? {
            writeln!(stderr, "navigator: aborted, no directories removed").pipe_exit("stderr")?;
            return Ok(());
        }

        for (path, _) in &candidates {
            db.remove(path);
        }
        db.save()?;

        writeln!(stderr, "navigator: removed {} directories", candidates.len())
            .pipe_exit("stderr")?;
        Ok(())
    }
}

impl Cleanup {
    fn confirm(count: usize) -> Result<bool> {
        let stderr = &mut io::stderr();
        write!(stderr, "navigator: remove {count} directories? [y/N] ").pipe_exit("stderr")?;
        stderr.flush().pipe_exit("stderr")?;

        let mut input = String::new();
        io::stdin().read_line(&mut input).context("failed to read confirmation")?;
        Ok(matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
    }
}
