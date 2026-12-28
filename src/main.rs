mod tools;
use std::{
    fs::FileType,
    io::{BufWriter, Write},
    os::windows::fs::FileTypeExt,
    process::ExitCode,
};
use tools::{ATTR, DIR, ERROR, FILE, ONE_GB, ONE_KB, ONE_MB, RESET, SUCCESS, VALUE};

fn size(meta_len: u64) -> String {
    match meta_len {
        _ if meta_len < ONE_KB => {
            format!("{VALUE}{:.1} Б{RESET}", meta_len as f64 / ONE_GB as f64)
        }
        _ if meta_len < ONE_MB => {
            format!("{VALUE}{:.1} КБ{RESET}", meta_len as f64 / ONE_KB as f64)
        }
        _ if meta_len < ONE_GB => {
            format!("{VALUE}{:.1} МБ{RESET}", meta_len as f64 / ONE_MB as f64)
        }
        _ => format!("{VALUE}{:.1} ГБ{RESET}", meta_len as f64 / ONE_GB as f64),
    }
}

fn file_type(ft: FileType) -> String {
    match ft {
        _ if ft.is_dir() => format!("{DIR}[dir]{RESET}         "),
        _ if ft.is_file() => format!("{FILE}[file]{RESET}        "),
        _ if ft.is_symlink_dir() => format!("{DIR}[symlink_dir]{RESET} "),
        _ if ft.is_symlink_file() => format!("{FILE}[symlink_file]{RESET}"),
        _ if ft.is_symlink() => format!("{FILE}[symlink]{RESET}     "),
        _ => format!("{FILE}[unknown]{RESET}     "),
    }
}

fn print(entries: std::fs::ReadDir, path: String) -> std::io::Result<()> {
    println!("{SUCCESS}Информация о директории (путь: {path:?}){RESET}");

    let start = std::time::Instant::now();
    let mut files: Vec<(String, String, String)> = Vec::new();
    let mut max_len: usize = 0;
    let mut file_count = 0;
    let mut directory_count = 0;
    let mut total_files_size: u64 = 0;

    for entry in entries {
        let Ok(file) = entry else {
            continue;
        };

        let Ok(ft) = file.file_type() else {
            continue;
        };

        let Ok(meta) = file.metadata() else {
            continue;
        };

        let name_str = file.file_name().to_string_lossy().into_owned();

        if name_str.len() > max_len {
            max_len = name_str.len();
        }

        let size = match ft {
            _ if ft.is_dir() || ft.is_symlink_dir() => {
                directory_count += 1;
                format!("{VALUE}<DIR>{RESET}")
            }
            _ if ft.is_symlink() => {
                file_count += 1;
                size(meta.len())
            }
            _ => {
                file_count += 1;
                total_files_size += meta.len();
                size(meta.len())
            }
        };

        let file_type = file_type(ft);
        files.push((file_type, name_str, size));
    }

    let total_size = size(total_files_size);
    let width = max_len + 2;
    let stdout = std::io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    for (file_type, name, size) in files {
        writeln!(
            writer,
            "{file_type:<4} {ATTR}name:{VALUE} {name:<width$} {ATTR}size: {VALUE}{size}{RESET}"
        )?;
    }
    writer.flush()?;

    println!();
    println!("{ATTR}количество файлов: {VALUE}{file_count}",);
    println!("{ATTR}количество директорий: {VALUE}{directory_count}");
    println!("{ATTR}общий размер файлов: {VALUE}{total_size}{RESET}");
    println!();
    println!("{SUCCESS}Выполнено за {VALUE}{:?}{RESET}", start.elapsed());
    Ok(())
}

fn main() -> ExitCode {
    let args = std::env::args().nth(1);

    let arg = match args {
        Some(value) => value,
        None => {
            eprintln!("{ERROR}Ошибка: вы не указали путь к директории.{RESET}",);
            return ExitCode::FAILURE;
        }
    };

    match arg.as_str() {
        "-v" | "--version" => {
            println!("Версия {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        "-h" | "--help" => {
            println!("dir_info показывает содержимое директории и информацию о содержимом.");
            println!(
                "Необходимые аргументы: путь к директории, указывается первым, если вы не используете флаги."
            );
            println!();
            println!("флаги:");
            println!("\t-v, --version: показывают версию dir_info");
            println!("\t-h, --help: помощь");
            return ExitCode::SUCCESS;
        }
        _ => (),
    }

    match std::fs::read_dir(&arg) {
        Ok(entries) => match print(entries, arg) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{ERROR}Ошибка: ошибка буфера.{RESET}");
                eprintln!("{ATTR}Текст ошибки: {ERROR}{e}{RESET}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{ERROR}Ошибка: ошибка при попытке открыть директорию.{RESET}");
            eprintln!("{ATTR}текст ошибки: {ERROR}{e}{RESET}",);
            return ExitCode::FAILURE;
        }
    }
}
