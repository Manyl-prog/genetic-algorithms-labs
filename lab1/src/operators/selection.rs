use rand::Rng;

use crate::individual::Individual;

/// Турнирная селекция для задачи минимизации.
/// Кандидаты выбираются с возвращением, поэтому размер турнира
/// не обязан быть меньше размера популяции.
pub fn tournament<'a, R: Rng + ?Sized>(
    population: &'a [Individual],
    tournament_size: usize,
    rng: &mut R,
) -> &'a Individual {
    let mut best: Option<&Individual> = None;

    for _ in 0..tournament_size {
        let index = rng.gen_range(0..population.len());
        let candidate = &population[index];
        if best.map_or(true, |current| candidate.fitness < current.fitness) {
            best = Some(candidate);
        }
    }

    best.expect("Популяция не должна быть пустой")
}
