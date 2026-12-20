use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::config::Config;
use crate::fitness::ackley;
use crate::individual::Individual;
use crate::operators::{crossover, mutation, selection};

#[derive(Clone, Debug)]
pub struct TracePoint {
    pub generation: usize,
    pub evaluations: usize,
    pub best_fitness: f64,
    pub mean_fitness: f64,
}

#[derive(Clone, Debug)]
pub struct RunResult {
    pub seed: u64,
    pub best_fitness: f64,
    pub best_genes: Vec<f64>,
    pub evaluations: usize,
    pub trace: Vec<TracePoint>,
}

fn evaluate(genes: Vec<f64>) -> Individual {
    let fitness = ackley(&genes);
    Individual::new(genes, fitness)
}

fn random_genes<R: Rng + ?Sized>(config: &Config, rng: &mut R) -> Vec<f64> {
    (0..config.dimension)
        .map(|_| rng.gen_range(config.lower_bound..=config.upper_bound))
        .collect()
}

fn mean_fitness(population: &[Individual]) -> f64 {
    population.iter().map(|ind| ind.fitness).sum::<f64>() / population.len() as f64
}

fn sort_population(population: &mut [Individual]) {
    population.sort_by(|a, b| a.fitness.total_cmp(&b.fitness));
}

fn make_child<R: Rng + ?Sized>(
    population: &[Individual],
    config: &Config,
    mutation_probability: f64,
    rng: &mut R,
) -> Individual {
    let parent1 = selection::tournament(population, config.tournament_size, rng);
    let parent2 = selection::tournament(population, config.tournament_size, rng);
    let mut genes = crossover::arithmetic(
        &parent1.genes,
        &parent2.genes,
        config.crossover_probability,
        rng,
    );
    mutation::gaussian(
        &mut genes,
        mutation_probability,
        config.mutation_sigma,
        config.lower_bound,
        config.upper_bound,
        rng,
    );
    evaluate(genes)
}

pub fn run(config: &Config, mutation_probability: f64, seed: u64) -> RunResult {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);

    let mut population: Vec<Individual> = (0..config.population_size)
        .map(|_| evaluate(random_genes(config, &mut rng)))
        .collect();
    sort_population(&mut population);

    let mut evaluations = population.len();
    let mut best = population[0].clone();
    let mut generation = 0usize;
    let mut trace = vec![TracePoint {
        generation,
        evaluations,
        best_fitness: best.fitness,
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
            let child = make_child(&population, config, mutation_probability, &mut rng);
            if child.fitness < best.fitness {
                best = child.clone();
            }
            next.push(child);
            evaluations += 1;
        }

        // Если бюджет закончился посреди поколения, сохраняем лучших родителей,
        // чтобы популяция не уменьшалась искусственно.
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
        if population[0].fitness < best.fitness {
            best = population[0].clone();
        }

        trace.push(TracePoint {
            generation,
            evaluations,
            best_fitness: best.fitness,
            mean_fitness: mean_fitness(&population),
        });
    }

    RunResult {
        seed,
        best_fitness: best.fitness,
        best_genes: best.genes,
        evaluations,
        trace,
    }
}

pub fn random_search(config: &Config, seed: u64) -> RunResult {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut best_fitness = f64::INFINITY;
    let mut best_genes = Vec::new();
    let mut evaluations = 0usize;
    let mut generation = 0usize;
    let mut trace = Vec::new();

    while evaluations < config.evaluation_budget {
        let batch = config
            .population_size
            .min(config.evaluation_budget - evaluations);
        let mut batch_sum = 0.0;

        for _ in 0..batch {
            let genes = random_genes(config, &mut rng);
            let value = ackley(&genes);
            evaluations += 1;
            batch_sum += value;
            if value < best_fitness {
                best_fitness = value;
                best_genes = genes;
            }
        }

        generation += 1;
        trace.push(TracePoint {
            generation,
            evaluations,
            best_fitness,
            mean_fitness: batch_sum / batch as f64,
        });
    }

    RunResult {
        seed,
        best_fitness,
        best_genes,
        evaluations,
        trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn tiny_config() -> Config {
        Config {
            dimension: 9,
            population_size: 20,
            evaluation_budget: 200,
            crossover_probability: 0.9,
            mutation_probability: 0.2,
            mutation_sigma: 1.0,
            tournament_size: 3,
            elite_count: 1,
            runs: 1,
            base_seed: 1,
            lower_bound: -32.768,
            upper_bound: 32.768,
            comparison_mutation_probability: 0.2,
        }
    }

    #[test]
    fn same_seed_is_reproducible() {
        let config = tiny_config();
        let first = run(&config, config.mutation_probability, 42);
        let second = run(&config, config.mutation_probability, 42);
        assert_eq!(first.best_fitness, second.best_fitness);
        assert_eq!(first.best_genes, second.best_genes);
        assert_eq!(first.evaluations, config.evaluation_budget);
    }

    #[test]
    fn random_search_uses_full_budget() {
        let config = tiny_config();
        let result = random_search(&config, 7);
        assert_eq!(result.evaluations, config.evaluation_budget);
        assert_eq!(result.best_genes.len(), config.dimension);
    }
}
