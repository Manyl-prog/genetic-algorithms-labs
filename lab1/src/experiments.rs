use std::error::Error;
use std::fs;

use crate::config::Config;
use crate::genetic_algorithm::{self, RunResult, TracePoint};

pub fn run_all(config: &Config) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all("results")?;

    let mut runs_writer = csv::Writer::from_path("results/runs.csv")?;
    let mut header = vec![
        "experiment".to_string(),
        "run".to_string(),
        "seed".to_string(),
        "evaluations".to_string(),
        "best_fitness".to_string(),
    ];
    for i in 1..=config.dimension {
        header.push(format!("x{i}"));
    }
    runs_writer.write_record(&header)?;

    let mut trace_writer = csv::Writer::from_path("results/convergence.csv")?;
    trace_writer.write_record([
        "experiment",
        "run",
        "seed",
        "generation",
        "evaluations",
        "best_fitness",
        "mean_fitness",
    ])?;

    let experiments = [
        ("ga_mutation_1_over_9", config.mutation_probability, 0u64),
        (
            "ga_mutation_0_2",
            config.comparison_mutation_probability,
            1_000_000u64,
        ),
    ];

    for (experiment, mutation_probability, seed_offset) in experiments {
        println!("Запуск эксперимента: {experiment}");
        for run_index in 0..config.runs {
            let seed = config.base_seed + seed_offset + run_index as u64;
            let result = genetic_algorithm::run(config, mutation_probability, seed);
            write_run(&mut runs_writer, experiment, run_index, &result)?;
            write_trace(
                &mut trace_writer,
                experiment,
                run_index,
                result.seed,
                &result.trace,
            )?;
            println!(
                "  запуск {:>2}: seed = {}, лучшее f = {:.8}",
                run_index + 1,
                seed,
                result.best_fitness
            );
        }
    }

    println!("Запуск базового случайного поиска");
    for run_index in 0..config.runs {
        let seed = config.base_seed + 2_000_000 + run_index as u64;
        let result = genetic_algorithm::random_search(config, seed);
        write_run(&mut runs_writer, "random_search", run_index, &result)?;
        write_trace(
            &mut trace_writer,
            "random_search",
            run_index,
            result.seed,
            &result.trace,
        )?;
        println!(
            "  запуск {:>2}: seed = {}, лучшее f = {:.8}",
            run_index + 1,
            seed,
            result.best_fitness
        );
    }

    runs_writer.flush()?;
    trace_writer.flush()?;
    fs::write(
        "results/used_config.json",
        serde_json::to_string_pretty(config)?,
    )?;
    Ok(())
}

fn write_run(
    writer: &mut csv::Writer<fs::File>,
    experiment: &str,
    run_index: usize,
    result: &RunResult,
) -> Result<(), Box<dyn Error>> {
    let mut record = vec![
        experiment.to_string(),
        run_index.to_string(),
        result.seed.to_string(),
        result.evaluations.to_string(),
        format!("{:.15}", result.best_fitness),
    ];
    for gene in &result.best_genes {
        record.push(format!("{gene:.12}"));
    }
    writer.write_record(&record)?;
    Ok(())
}

fn write_trace(
    writer: &mut csv::Writer<fs::File>,
    experiment: &str,
    run_index: usize,
    seed: u64,
    trace: &[TracePoint],
) -> Result<(), Box<dyn Error>> {
    for point in trace {
        writer.write_record([
            experiment.to_string(),
            run_index.to_string(),
            seed.to_string(),
            point.generation.to_string(),
            point.evaluations.to_string(),
            format!("{:.15}", point.best_fitness),
            format!("{:.15}", point.mean_fitness),
        ])?;
    }
    Ok(())
}
