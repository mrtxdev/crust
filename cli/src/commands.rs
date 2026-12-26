use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;

use core::archive::write_entry;
use core::header::Header;
use core::unarchive::{list_entries, unarchive_all};

use crate::tree::print_entries_tree;
use crate::ui::print_help;

pub enum Command {
    Help,
    Pack {
        inputs: Vec<PathBuf>,
        output: PathBuf,
    },
    Unarchive {
        input: PathBuf,
        output: Option<PathBuf>,
    },
    List {
        input: PathBuf,
    },
}

pub fn run() {
    let cmd = match parse_args(std::env::args()) {
        Ok(cmd) => cmd,
        Err(msg) => {
            eprintln!("Erro: {msg}\n");
            print_help();
            process::exit(1);
        }
    };

    if let Err(err) = execute(cmd) {
        eprintln!("Falha na operação: {err}");
        process::exit(1);
    }
}

fn ensure_cst_extension(path: PathBuf) -> PathBuf {
    if path.extension() == Some(OsStr::new("cst")) {
        path
    } else {
        let mut os = path.into_os_string();
        os.push(".cst");
        PathBuf::from(os)
    }
}

pub fn parse_args<I, S>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter().map(|s| s.as_ref().to_string());
    let _bin = iter.next();

    let Some(subcmd) = iter.next() else {
        return Ok(Command::Help);
    };

    match subcmd.as_str() {
        "-h" | "--help" | "help" => Ok(Command::Help),

        "pack" | "archive" => {
            let items: Vec<PathBuf> = iter.map(PathBuf::from).collect();

            if items.len() < 2 {
                return Err("Uso: crust pack <arquivo1> [arquivo2...] <saida.cst>".to_string());
            }

            let output = ensure_cst_extension(items.last().unwrap().clone());
            let inputs = items[..items.len() - 1].to_vec();

            Ok(Command::Pack { inputs, output })
        }

        "-u" | "unpack" => {
            let input = iter
                .next()
                .ok_or_else(|| "Informe o arquivo .cst para descompactar.".to_string())?;
            let output = iter.next().map(PathBuf::from);

            if iter.next().is_some() {
                return Err("Argumentos extras inesperados no comando de extrair.".to_string());
            }

            Ok(Command::Unarchive {
                input: PathBuf::from(input),
                output,
            })
        }

        "list" | "ls" => {
            let input = iter
                .next()
                .ok_or_else(|| "Informe o caminho do arquivo .cst após `list`.".to_string())?;

            if iter.next().is_some() {
                return Err("Argumentos extras inesperados no comando list.".to_string());
            }

            Ok(Command::List {
                input: PathBuf::from(input),
            })
        }

        other => Err(format!("Comando desconhecido: '{other}'")),
    }
}

pub fn execute(cmd: Command) -> io::Result<()> {
    match cmd {
        Command::Help => {
            print_help();
            Ok(())
        }
        Command::Pack { inputs, output } => run_pack(&inputs, &output),
        Command::Unarchive { input, output } => run_unarchive(&input, output.as_deref()),
        Command::List { input } => run_list(&input),
    }
}

fn run_pack(inputs: &[PathBuf], output: &Path) -> io::Result<()> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let mut writer = File::create(output)?;

    for input in inputs {
        let mut header = Header::new(input)?;
        let mut reader = File::open(input)?;
        write_entry(&mut header, &mut writer, &mut reader)?;
    }

    println!(
        "Compactado com sucesso ({} item(ns)): {}",
        inputs.len(),
        output.display()
    );
    Ok(())
}

fn run_unarchive(input: &Path, output: Option<&Path>) -> io::Result<()> {
    let mut reader = File::open(input)?;
    let entries = unarchive_all(&mut reader)?;

    if entries.is_empty() {
        println!("Nenhuma entrada encontrada em: {}", input.display());
        return Ok(());
    }

    let multiple = entries.len() > 1;

    for entry in &entries {
        let safe_name = Path::new(&entry.file_name)
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("arquivo_extraido"));

        let dest_path = match output {
            Some(path) if multiple || path.is_dir() => path.join(&safe_name),
            Some(path) => path.to_path_buf(),
            None => safe_name,
        };

        if let Some(parent) = dest_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut out_file = File::create(&dest_path)?;
        out_file.write_all(&entry.data)?;
        println!("Extraído com sucesso para: {}", dest_path.display());
    }

    Ok(())
}

fn run_list(input: &Path) -> io::Result<()> {
    if !input.exists() {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            format!("Arquivo não encontrado: {}", input.display()),
        ));
    }

    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    let entries = list_entries(&mut reader)?;

    let root_label = input
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| input.display().to_string());

    print_entries_tree(&root_label, entries);
    Ok(())
}
