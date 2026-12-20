use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::config::Config;
use crate::constraints::{evaluate_raw, penalty_fitness, repair};
use crate::individual::Individual;
use crate::operators::crossover::{self, CrossoverKind};
use crate::operators::mutation;
use crate::operators::selection;
use crate::problem::Problem;

#[derive(Clone, Copy, Debug)]
pub enum ConstraintHandling {
    Repair,
    Penalty { coefficient: f64 },
}

#[derive(Clone, Copy, Debug)]
pub enum MutationKind {
    BitFlip,
    SwapInclusion,
}

#[derive(Clone, Debug)]
pub struct TracePoint {
    pub generation: usize,
    pub evaluations: usize,
    pub best_value: i32,
    pub mean_fitness: f64,
}

#[derive(Clone, Debug)]
pub struct RunResult {
    pub seed: u64,
    pub best_value: i32,
    pub best_genes: Vec<u8>,
    pub evaluations: usize,
    pub feasible: bool,
    pub trace: Vec<TracePoint>,
}

fn random_genes<R: Rng + ?Sized>(n: usize, rng: &mut R) -> Vec<u8> {
    (0..n).map(|_| u8::from(rng.gen::<bool>())).collect()
}

fn mean_fitness(population: &[Individual]) -> f64 {
    population.iter().map(|ind| ind.fitness).sum::<f64>() / population.len() as f64
}

fn sort_population(population: &mut [Individual]) {
    population.sort_by(|a, b| b.fitness.total_cmp(&a.fitness));
}

fn build_individual(
    problem: &Problem,
    mut genes: Vec<u8>,
    handling: ConstraintHandling,
) -> Individual {
    match handling {
        ConstraintHandling::Repair => {
            repair(problem, &mut genes);
            let evaluation = evaluate_raw(problem, &genes);
            Individual::new(genes, evaluation.value as f64)
        }
        ConstraintHandling::Penalty { coefficient } => {
            let (fitness, _) = penalty_fitness(problem, &genes, coefficient);
            Individual::new(genes, fitness)
        }
    }
}

fn consider_best(problem: &Problem, genes: &[u8], best_value: &mut i32, best_genes: &mut Vec<u8>) {
    let mut candidate = genes.to_vec();
    repair(problem, &mut candidate);
    let evaluation = evaluate_raw(problem, &candidate);
    if evaluation.feasible && evaluation.value > *best_value {
        *best_value = evaluation.value;
        *best_genes = candidate;
    }
}

pub fn run(
    config: &Config,
    problem: &Problem,
    handling: ConstraintHandling,
    crossover_kind: CrossoverKind,
    mutation_kind: MutationKind,
    seed: u64,
) -> RunResult {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let n = problem.len();

    let mut population: Vec<Individual> = (0..config.population_size)
        .map(|_| build_individual(problem, random_genes(n, &mut rng), handling))
        .collect();
    sort_population(&mut population);

    let mut evaluations = population.len();
    let mut best_value = i32::MIN;
    let mut best_genes = vec![0; n];
    for individual in &population {
        consider_best(problem, &individual.genes, &mut best_value, &mut best_genes);
    }

    let mut generation = 0usize;
    let mut trace = vec![TracePoint {
        generation,
        evaluations,
        best_value,
        mean_fitness: mean_fitness(&population),
    }];

    let offspring_needed = config.population_size - config.elite_count;

    while evaluations < config.evaluation_budget {
        generation += 1;
        sort_population(&mut population);

        let mut next = Vec::with_capacity(config.population_size);
        for elite in population.iter().take(config.elite_count) {
            next.push(elite.clone());
        }

        let remaining = config.evaluation_budget - evaluations;
        let children_to_create = offspring_needed.min(remaining);

        for _ in 0..children_to_create {
            let parent1 = selection::tournament(&population, config.tournament_size, &mut rng);
            let parent2 = selection::tournament(&population, config.tournament_size, &mut rng);
            let mut genes = crossover::apply(
                crossover_kind,
                &parent1.genes,
                &parent2.genes,
                config.crossover_probability,
                &mut rng,
            );
            match mutation_kind {
                MutationKind::BitFlip => {
                    mutation::bit_flip(&mut genes, config.mutation_probability, &mut rng);
                }
                MutationKind::SwapInclusion => {
                    mutation::swap_inclusion(&mut genes, 0.35, &mut rng);
                }
            }

            let child = build_individual(problem, genes, handling);
            consider_best(problem, &child.genes, &mut best_value, &mut best_genes);
            next.push(child);
            evaluations += 1;
        }

        if next.len() < config.population_size {
            for parent in population.iter().skip(config.elite_count) {
                if next.len() == config.population_size {
                    break;
                }
                next.push(parent.clone());
            }
        }

        sort_population(&mut next);
        population = next;
        trace.push(TracePoint {
            generation,
            evaluations,
            best_value,
            mean_fitness: mean_fitness(&population),
        });
    }

    let feasible = evaluate_raw(problem, &best_genes).feasible;
    RunResult {
        seed,
        best_value,
        best_genes,
        evaluations,
        feasible,
        trace,
    }
}

pub fn random_feasible_search(config: &Config, problem: &Problem, seed: u64) -> RunResult {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut best_value = i32::MIN;
    let mut best_genes = vec![0; problem.len()];
    let mut evaluations = 0usize;
    let mut generation = 0usize;
    let mut trace = Vec::new();

    while evaluations < config.evaluation_budget {
        let batch = config
            .population_size
            .min(config.evaluation_budget - evaluations);
        let mut batch_sum = 0.0;

        for _ in 0..batch {
            let mut genes = random_genes(problem.len(), &mut rng);
            repair(problem, &mut genes);
            let evaluation = evaluate_raw(problem, &genes);
            evaluations += 1;
            batch_sum += evaluation.value as f64;
            if evaluation.feasible && evaluation.value > best_value {
                best_value = evaluation.value;
                best_genes = genes;
            }
        }

        generation += 1;
        trace.push(TracePoint {
            generation,
            evaluations,
            best_value,
            mean_fitness: batch_sum / batch as f64,
        });
    }

    let feasible = evaluate_raw(problem, &best_genes).feasible;
    RunResult {
        seed,
        best_value,
        best_genes,
        evaluations,
        feasible,
        trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::operators::crossover::CrossoverKind;
    use crate::problem::Problem;

    fn tiny_config() -> Config {
        Config {
            population_size: 20,
            evaluation_budget: 200,
            crossover_probability: 0.9,
            mutation_probability: 0.05,
            tournament_size: 3,
            elite_count: 1,
            runs: 1,
            base_seed: 1,
            penalty_low: 2.0,
            penalty_high: 12.0,
            data_path: "data/features.json".to_string(),
        }
    }

    #[test]
    fn repair_run_is_feasible_and_reproducible() {
        let config = tiny_config();
        let problem = Problem::from_file("data/features.json").unwrap();
        let first = run(
            &config,
            &problem,
            ConstraintHandling::Repair,
            CrossoverKind::OnePoint,
            MutationKind::BitFlip,
            42,
        );
        let second = run(
            &config,
            &problem,
            ConstraintHandling::Repair,
            CrossoverKind::OnePoint,
            MutationKind::BitFlip,
            42,
        );
        assert!(first.feasible);
        assert_eq!(first.best_value, second.best_value);
        assert_eq!(first.best_genes, second.best_genes);
        assert_eq!(first.evaluations, config.evaluation_budget);
    }
}
