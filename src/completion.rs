use std::io;

use clap::CommandFactory;
use clap_complete::{Shell, generate};

use crate::cli::Cli;

pub fn print(shell: Shell) {
    let mut command = Cli::command();
    generate(shell, &mut command, "ttrack", &mut io::stdout().lock());
}
