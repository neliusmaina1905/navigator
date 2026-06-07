use std::io::{self, Write};

use anyhow::Result;

use crate::cmd::{Recent, Run};
use crate::db::{Database, Dir, Epoch};
use crate::error::BrokenPipeHandler;
use crate::util;

impl Run for Recent {
    fn run(&self) -> Result<()> {
        let db = Database::open()?;
        let now = util::current_time()?;
        self.recent(&db, now)
    }
}

impl Recent {
    fn recent(&self, db: &Database, now: Epoch) -> Result<()> {
        let handle = &mut io::stdout().lock();

        // Sort directories by last accessed time, most recent first.
        let mut dirs: Vec<&Dir> = db.dirs().iter().collect();
        dirs.sort_unstable_by(|a, b| b.last_accessed.cmp(&a.last_accessed));

        let limit = self.limit.min(dirs.len());
        for dir in dirs.into_iter().take(limit) {
            let dir = if self.score { dir.display().with_score(now) } else { dir.display() };
            writeln!(handle, "{dir}").pipe_exit("stdout")?;
        }

        Ok(())
    }
}
