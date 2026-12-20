mod config;
mod constraints;
mod experiments;
mod genetic_algorithm;
mod heuristic;
mod individual;
mod operators;
mod problem;

use std::env;
use std::error::Error;
use std::path::PathBuf;

use config::Config;
use problem::Problem;

fn main() -> Result<(), Box<dyn Error>> {
    let config_path = parse_config_path()?;
    let config = Config::from_file(&config_path)?;
    let problem = Problem::from_file(&config.data_path)?;
    experiments::run_all(&config, &problem)?;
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
Лабораторная работа №2: выбор функций программного продукта

Использование:
  cargo run --release
  cargo run --release -- --config config.json

Параметры алгоритма задаются в JSON-файле конфигурации.
Входные данные читаются из data/features.json."
    );
}
