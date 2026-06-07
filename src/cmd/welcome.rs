use std::io::{self, Write};

use anyhow::Result;

use crate::cmd::{Run, Welcome};
use crate::config;
use crate::error::BrokenPipeHandler;

impl Run for Welcome {
    fn run(&self) -> Result<()> {
        const DEFAULT_MESSAGE: &str = "Welcome to navigator! Type `z <dir>` to jump around.";

        let message = self
            .message
            .clone()
            .or_else(config::welcome)
            .unwrap_or_else(|| DEFAULT_MESSAGE.to_string());

        let handle = &mut io::stdout().lock();
        writeln!(handle, "{message}").pipe_exit("stdout")
    }
}
