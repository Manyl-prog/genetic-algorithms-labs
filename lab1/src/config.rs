use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub struct Config {
    pub dimension: usize,
    pub population_size: usize,
    pub evaluation_budget: usize,
    pub crossover_probability: f64,
    pub mutation_probability: f64,
    pub mutation_sigma: f64,
    pub tournament_size: usize,
    pub elite_count: usize,
    pub runs: usize,
    pub base_seed: u64,
    pub lower_bound: f64,
    pub upper_bound: f64,
    pub comparison_mutation_probability: f64,
}

impl Config {
    pub fn from_file(path: &Path) -> Result<Self, Box<dyn Error>> {
        let contents = fs::read_to_string(path)?;
        let config: Self = serde_json::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.dimension == 0 {
            return Err("dimension должен быть положительным".into());
        }
        if self.population_size < 2 {
            return Err("population_size должен быть не меньше 2".into());
        }
        if self.elite_count == 0 || self.elite_count >= self.population_size {
            return Err("elite_count должен быть в диапазоне [1, population_size)".into());
        }
        if self.evaluation_budget < self.population_size {
            return Err("evaluation_budget меньше размера начальной популяции".into());
        }
        if self.tournament_size == 0 || self.runs == 0 {
            return Err("tournament_size и runs должны быть положительными".into());
        }
        if !(0.0..=1.0).contains(&self.crossover_probability)
            || !(0.0..=1.0).contains(&self.mutation_probability)
            || !(0.0..=1.0).contains(&self.comparison_mutation_probability)
        {
            return Err("Вероятности должны находиться в диапазоне [0, 1]".into());
        }
        if self.mutation_sigma < 0.0 || self.lower_bound >= self.upper_bound {
            return Err("Некорректные границы или масштаб мутации".into());
        }
        Ok(())
    }
}
