mod add;
mod cmd;
mod edit;
mod import;
mod init;
mod query;
mod remove;

use anyhow::Result;
use clap::CommandFactory as _;

pub use crate::cmd::cmd::*;

pub trait Run {
    fn run(&self) -> Result<()>;
}

impl Run for Cmd {
    fn run(&self) -> Result<()> {
        if self.welcome {
            return print_welcome();
        }

        match &self.command {
            Some(Command::Add(cmd)) => cmd.run(),
            Some(Command::Edit(cmd)) => cmd.run(),
            Some(Command::Import(cmd)) => cmd.run(),
            Some(Command::Init(cmd)) => cmd.run(),
            Some(Command::Query(cmd)) => cmd.run(),
            Some(Command::Remove(cmd)) => cmd.run(),
            None => {
                Cmd::command().print_help()?;
                Ok(())
            }
        }
    }
}

fn print_welcome() -> Result<()> {
    println!("Welcome to Navigator!");
    println!("{BRANDING}.");
    println!();
    println!(
        "Navigator helps you jump to your most-used directories in a flash. Happy navigating!"
    );
    Ok(())
}
