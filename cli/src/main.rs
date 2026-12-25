mod commands;
mod ui;

use std::process;

fn main() {
    let cmd = match commands::parse_args(std::env::args()) {
        Ok(cmd) => cmd,
        Err(msg) => {
            eprintln!("Erro: {msg}\n");
            ui::print_help();
            process::exit(1);
        }
    };

    if let Err(err) = commands::execute(cmd) {
        eprintln!("Falha na operação: {err}");
        process::exit(1);
    }
}