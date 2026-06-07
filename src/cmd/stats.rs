use std::io::{self, Write};

use anyhow::Result;

use crate::cmd::{Run, Stats};
use crate::db::{Database, Dir, Epoch};
use crate::error::BrokenPipeHandler;
use crate::util;

impl Run for Stats {
    fn run(&self) -> Result<()> {
        let db = Database::open()?;
        let now = util::current_time()?;
        self.stats(&db, now)
    }
}

impl Stats {
    fn stats(&self, db: &Database, now: Epoch) -> Result<()> {
        let handle = &mut io::stdout().lock();

        let dirs = db.dirs();
        let total_entries = dirs.len();
        let total_rank: f64 = dirs.iter().map(|dir| dir.rank).sum();
        let total_score: f64 = dirs.iter().map(|dir| dir.score(now)).sum();

        writeln!(handle, "Entries:     {total_entries}").pipe_exit("stdout")?;
        writeln!(handle, "Total rank:  {total_rank:.1}").pipe_exit("stdout")?;
        writeln!(handle, "Total score: {total_score:.1}").pipe_exit("stdout")?;

        if total_entries == 0 {
            return Ok(());
        }

        // Sort directories by score, highest first.
        let mut ranked: Vec<&Dir> = dirs.iter().collect();
        ranked.sort_unstable_by(|a, b| b.score(now).total_cmp(&a.score(now)));

        let limit = self.limit.min(ranked.len());
        writeln!(handle, "\nTop {limit} directories:").pipe_exit("stdout")?;
        for dir in ranked.into_iter().take(limit) {
            let dir = dir.display().with_score(now);
            writeln!(handle, "{dir}").pipe_exit("stdout")?;
        }

        Ok(())
    }
}
