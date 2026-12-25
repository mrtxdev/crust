use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use core::archive::write_entry;
use core::header::Header;
use core::unarchive::unarchive;

pub enum Command {
    Help,
    Pack {
        input: PathBuf,
        output: PathBuf,
    },
    Unarchive {
        input: PathBuf,
        output: Option<PathBuf>,
    },
}

pub fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let _program_name = iter.next();

    let Some(first) = iter.next() else {
        return Err("Nenhum comando informado.".to_string());
    };

    match first.as_str() {
        "-h" | "--help" => Ok(Command::Help),

        "pack" | "archive" => {
            let input = iter
                .next()
                .ok_or_else(|| "Informe o arquivo de entrada para compactar.".to_string())?;
            let output = iter
                .next()
                .ok_or_else(|| "Informe o arquivo de saída (.cst).".to_string())?;

            if iter.next().is_some() {
                return Err("Argumentos extras inesperados no comando de compactar.".to_string());
            }

            Ok(Command::Pack {
                input: PathBuf::from(input),
                output: PathBuf::from(output),
            })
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

        other => Err(format!("Comando desconhecido: '{other}'")),
    }
}

pub fn execute(cmd: Command) -> io::Result<()> {
    match cmd {
        Command::Help => {
            crate::ui::print_help();
            Ok(())
        }
        Command::Pack { input, output } => run_pack(&input, &output),
        Command::Unarchive { input, output } => run_unarchive(&input, output.as_deref()),
    }
}

fn ensure_cst_extension(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();

    if file_name.ends_with(".cst") {
        path.to_path_buf()
    } else {
        let mut s = path.as_os_str().to_os_string();
        s.push(".cst");
        PathBuf::from(s)
    }
}

fn run_pack(input: &Path, output: &Path) -> io::Result<()> {
    let output_path = ensure_cst_extension(output);
    let mut header = Header::new(input)?;

    let mut reader = File::open(input)?;
    let mut writer = File::create(&output_path)?;

    write_entry(&mut header, &mut writer, &mut reader)?;
    println!("Compactado com sucesso: {}", output_path.display());
    Ok(())
}

fn run_unarchive(input: &Path, output: Option<&Path>) -> io::Result<()> {
    let mut reader = File::open(input)?;

    let mut temp_buf = Vec::new();
    let extracted_name = unarchive(&mut reader, &mut temp_buf)?;

    let dest_path = match output {
        Some(path) if path.is_dir() => path.join(&extracted_name),
        Some(path) => path.to_path_buf(),
        None => PathBuf::from(&extracted_name),
    };

    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let mut out_file = File::create(&dest_path)?;
    std::io::Write::write_all(&mut out_file, &temp_buf)?;

    println!("Extraído com sucesso para: {}", dest_path.display());
    Ok(())
}
