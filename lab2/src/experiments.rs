use std::error::Error;
use std::fs;

use serde::Serialize;

use crate::config::Config;
use crate::constraints::{evaluate_raw, selected_names};
use crate::genetic_algorithm::{
    self, ConstraintHandling, MutationKind, RunResult, TracePoint,
};
use crate::heuristic;
use crate::operators::crossover::CrossoverKind;
use crate::problem::Problem;

#[derive(Serialize)]
struct SolutionView {
    feasible: bool,
    value: i32,
    cost: i32,
    duration: i32,
    missing_deps: usize,
    selected: Vec<String>,
    genes: Vec<u8>,
}

pub fn run_all(config: &Config, problem: &Problem) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all("results")?;
    println!(
        "Экземпляр: {} функций, бюджет {}, срок {}, seed данных {}",
        problem.len(),
        problem.budget,
        problem.max_duration,
        problem.seed
    );

    let mut runs_writer = csv::Writer::from_path("results/runs.csv")?;
    runs_writer.write_record([
        "experiment",
        "run",
        "seed",
        "evaluations",
        "best_value",
        "feasible",
        "selected_count",
    ])?;

    let mut trace_writer = csv::Writer::from_path("results/convergence.csv")?;
    trace_writer.write_record([
        "experiment",
        "run",
        "seed",
        "generation",
        "evaluations",
        "best_value",
        "mean_fitness",
    ])?;

    let experiments = [
        ExperimentSpec {
            name: "ga_repair_one_point",
            handling: ConstraintHandling::Repair,
            crossover: CrossoverKind::OnePoint,
            mutation: MutationKind::BitFlip,
            seed_offset: 0,
        },
        ExperimentSpec {
            name: "ga_repair_uniform",
            handling: ConstraintHandling::Repair,
            crossover: CrossoverKind::Uniform,
            mutation: MutationKind::BitFlip,
            seed_offset: 1_000_000,
        },
        ExperimentSpec {
            name: "ga_penalty_low",
            handling: ConstraintHandling::Penalty {
                coefficient: config.penalty_low,
            },
            crossover: CrossoverKind::OnePoint,
            mutation: MutationKind::BitFlip,
            seed_offset: 2_000_000,
        },
        ExperimentSpec {
            name: "ga_penalty_high",
            handling: ConstraintHandling::Penalty {
                coefficient: config.penalty_high,
            },
            crossover: CrossoverKind::OnePoint,
            mutation: MutationKind::BitFlip,
            seed_offset: 3_000_000,
        },
        ExperimentSpec {
            name: "ga_repair_swap_mutation",
            handling: ConstraintHandling::Repair,
            crossover: CrossoverKind::OnePoint,
            mutation: MutationKind::SwapInclusion,
            seed_offset: 4_000_000,
        },
    ];

    let mut global_best: Option<(String, RunResult)> = None;

    for spec in experiments {
        println!("Запуск эксперимента: {}", spec.name);
        for run_index in 0..config.runs {
            let seed = config.base_seed + spec.seed_offset + run_index as u64;
            let result = genetic_algorithm::run(
                config,
                problem,
                spec.handling,
                spec.crossover,
                spec.mutation,
                seed,
            );
            write_run(&mut runs_writer, spec.name, run_index, problem, &result)?;
            write_trace(
                &mut trace_writer,
                spec.name,
                run_index,
                result.seed,
                &result.trace,
            )?;
            println!(
                "  запуск {:>2}: seed = {}, ценность = {}, допустимо = {}",
                run_index + 1,
                seed,
                result.best_value,
                result.feasible
            );
            update_best(&mut global_best, spec.name, result);
        }
    }

    println!("Запуск случайного допустимого поиска");
    for run_index in 0..config.runs {
        let seed = config.base_seed + 5_000_000 + run_index as u64;
        let result = genetic_algorithm::random_feasible_search(config, problem, seed);
        write_run(
            &mut runs_writer,
            "random_feasible",
            run_index,
            problem,
            &result,
        )?;
        write_trace(
            &mut trace_writer,
            "random_feasible",
            run_index,
            result.seed,
            &result.trace,
        )?;
        println!(
            "  запуск {:>2}: seed = {}, ценность = {}",
            run_index + 1,
            seed,
            result.best_value
        );
        update_best(&mut global_best, "random_feasible", result);
    }

    let greedy_genes = heuristic::greedy(problem);
    let greedy_eval = evaluate_raw(problem, &greedy_genes);
    write_solution(
        "results/greedy_solution.json",
        problem,
        &greedy_genes,
    )?;
    println!(
        "Жадная эвристика: ценность = {}, стоимость = {}, срок = {}",
        greedy_eval.value, greedy_eval.cost, greedy_eval.duration
    );

    if let Some((method, result)) = global_best {
        write_solution("results/best_solution.json", problem, &result.best_genes)?;
        fs::write(
            "results/best_method.txt",
            format!(
                "method={method}\nseed={}\nvalue={}\n",
                result.seed, result.best_value
            ),
        )?;
    }

    write_examples(problem)?;
    runs_writer.flush()?;
    trace_writer.flush()?;
    fs::write(
        "results/used_config.json",
        serde_json::to_string_pretty(config)?,
    )?;
    Ok(())
}

struct ExperimentSpec {
    name: &'static str,
    handling: ConstraintHandling,
    crossover: CrossoverKind,
    mutation: MutationKind,
    seed_offset: u64,
}

fn update_best(best: &mut Option<(String, RunResult)>, method: &str, result: RunResult) {
    let replace = match best {
        Some((_, current)) => result.feasible && result.best_value > current.best_value,
        None => result.feasible,
    };
    if replace {
        *best = Some((method.to_string(), result));
    }
}

fn write_run(
    writer: &mut csv::Writer<fs::File>,
    experiment: &str,
    run_index: usize,
    problem: &Problem,
    result: &RunResult,
) -> Result<(), Box<dyn Error>> {
    let selected = result.best_genes.iter().filter(|gene| **gene == 1).count();
    writer.write_record([
        experiment.to_string(),
        run_index.to_string(),
        result.seed.to_string(),
        result.evaluations.to_string(),
        result.best_value.to_string(),
        result.feasible.to_string(),
        selected.to_string(),
    ])?;
    let _ = problem;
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
            point.best_value.to_string(),
            format!("{:.6}", point.mean_fitness),
        ])?;
    }
    Ok(())
}

fn write_solution(path: &str, problem: &Problem, genes: &[u8]) -> Result<(), Box<dyn Error>> {
    let evaluation = evaluate_raw(problem, genes);
    let view = SolutionView {
        feasible: evaluation.feasible,
        value: evaluation.value,
        cost: evaluation.cost,
        duration: evaluation.duration,
        missing_deps: evaluation.missing_deps,
        selected: selected_names(problem, genes),
        genes: genes.to_vec(),
    };
    fs::write(path, serde_json::to_string_pretty(&view)?)?;
    Ok(())
}

fn write_examples(problem: &Problem) -> Result<(), Box<dyn Error>> {
    let empty = vec![0; problem.len()];
    let greedy = heuristic::greedy(problem);

    let mut missing_dep = vec![0; problem.len()];
    if let Some(index) = problem
        .features
        .iter()
        .position(|feature| !feature.deps.is_empty())
    {
        missing_dep[index] = 1;
    }

    let overweight = vec![1; problem.len()];

    let examples = vec![
        ("feasible_empty", empty),
        ("feasible_greedy", greedy),
        ("infeasible_missing_dependency", missing_dep),
        ("infeasible_all_features", overweight),
    ];

    let mut views = Vec::new();
    for (name, genes) in examples {
        let evaluation = evaluate_raw(problem, &genes);
        views.push(serde_json::json!({
            "name": name,
            "feasible": evaluation.feasible,
            "value": evaluation.value,
            "cost": evaluation.cost,
            "duration": evaluation.duration,
            "missing_deps": evaluation.missing_deps,
            "selected": selected_names(problem, &genes),
        }));
    }

    fs::write("results/examples.json", serde_json::to_string_pretty(&views)?)?;
    Ok(())
}
