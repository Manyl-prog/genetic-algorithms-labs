use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
pub struct Feature {
    pub id: usize,
    pub name: String,
    pub value: i32,
    pub cost: i32,
    pub duration: i32,
    pub deps: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Problem {
    pub seed: u64,
    pub budget: i32,
    pub max_duration: i32,
    pub features: Vec<Feature>,
}

impl Problem {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let contents = fs::read_to_string(path)?;
        let problem: Self = serde_json::from_str(&contents)?;
        problem.validate()?;
        Ok(problem)
    }

    pub fn len(&self) -> usize {
        self.features.len()
    }

    fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.features.len() < 30 {
            return Err("В экземпляре должно быть не меньше 30 функций".into());
        }
        for (index, feature) in self.features.iter().enumerate() {
            if feature.id != index {
                return Err("Идентификаторы функций должны идти подряд с нуля".into());
            }
            for &dep in &feature.deps {
                if dep >= index {
                    return Err("Зависимость должна ссылаться на ранее описанную функцию".into());
                }
            }
        }
        Ok(())
    }
}
