use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Config {
    pub population_size: usize,
    pub evaluation_budget: usize,
    pub crossover_probability: f64,
    pub mutation_probability: f64,
    pub tournament_size: usize,
    pub elite_count: usize,
    pub runs: usize,
    pub base_seed: u64,
    pub penalty_low: f64,
    pub penalty_high: f64,
    pub data_path: String,
}

impl Config {
    pub fn from_file(path: &Path) -> Result<Self, Box<dyn Error>> {
        let contents = fs::read_to_string(path)?;
        let config: Self = serde_json::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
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
        {
            return Err("Вероятности должны находиться в диапазоне [0, 1]".into());
        }
        if self.penalty_low <= 0.0 || self.penalty_high <= 0.0 {
            return Err("Коэффициенты штрафа должны быть положительными".into());
        }
        Ok(())
    }
}
