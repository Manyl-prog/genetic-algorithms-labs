mod config;
mod experiments;
mod fitness;
mod genetic_algorithm;
mod individual;
mod operators;

use std::env;
use std::error::Error;
use std::path::PathBuf;

use config::Config;

fn main() -> Result<(), Box<dyn Error>> {
    let config_path = parse_config_path()?;
    let config = Config::from_file(&config_path)?;
    experiments::run_all(&config)?;
    println!("Эксперименты завершены. Результаты находятся в каталоге results/.");
    Ok(())
}

fn parse_config_path() -> Result<PathBuf, Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let mut config_path = PathBuf::from("config.json");

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => {
                let value = args.next().ok_or("После --config нужно указать путь к файлу")?;
                config_path = PathBuf::from(value);
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            other => {
                return Err(format!("Неизвестный аргумент: {other}. Используйте --help.").into());
            }
        }
    }

    Ok(config_path)
}

fn print_help() {
    println!(
        "\
Лабораторная работа №1: генетический алгоритм для функции Экли

Использование:
  cargo run --release
  cargo run --release -- --config config.json

Параметры алгоритма и серии запусков задаются в JSON-файле конфигурации."
    );
}
