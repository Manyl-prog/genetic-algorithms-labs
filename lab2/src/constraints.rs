use crate::problem::Problem;

#[derive(Clone, Debug)]
pub struct Evaluation {
    pub value: i32,
    pub cost: i32,
    pub duration: i32,
    pub missing_deps: usize,
    pub feasible: bool,
}

pub fn evaluate_raw(problem: &Problem, genes: &[u8]) -> Evaluation {
    let mut value = 0;
    let mut cost = 0;
    let mut duration = 0;
    let mut missing_deps = 0;

    for (index, feature) in problem.features.iter().enumerate() {
        if genes[index] == 0 {
            continue;
        }
        value += feature.value;
        cost += feature.cost;
        duration += feature.duration;
        for &dep in &feature.deps {
            if genes[dep] == 0 {
                missing_deps += 1;
            }
        }
    }

    let feasible = missing_deps == 0 && cost <= problem.budget && duration <= problem.max_duration;
    Evaluation {
        value,
        cost,
        duration,
        missing_deps,
        feasible,
    }
}

pub fn penalty_fitness(problem: &Problem, genes: &[u8], penalty: f64) -> (f64, Evaluation) {
    let evaluation = evaluate_raw(problem, genes);
    let cost_over = (evaluation.cost - problem.budget).max(0) as f64;
    let duration_over = (evaluation.duration - problem.max_duration).max(0) as f64;
    let fitness = evaluation.value as f64
        - penalty * (evaluation.missing_deps as f64 * 25.0 + cost_over + duration_over);
    (fitness, evaluation)
}

/// Восстанавливает допустимость: сначала замыкает зависимости,
/// затем удаляет функции вместе с теми, которые от них зависят.
pub fn repair(problem: &Problem, genes: &mut [u8]) {
    close_dependencies(problem, genes);

    while {
        let evaluation = evaluate_raw(problem, genes);
        evaluation.cost > problem.budget || evaluation.duration > problem.max_duration
    } {
        let Some(index) = worst_removable(problem, genes) else {
            break;
        };
        remove_with_dependents(problem, genes, index);
    }
}

fn close_dependencies(problem: &Problem, genes: &mut [u8]) {
    let mut changed = true;
    while changed {
        changed = false;
        for index in 0..problem.len() {
            if genes[index] == 0 {
                continue;
            }
            for &dep in &problem.features[index].deps {
                if genes[dep] == 0 {
                    genes[dep] = 1;
                    changed = true;
                }
            }
        }
    }
}

fn worst_removable(problem: &Problem, genes: &[u8]) -> Option<usize> {
    // Удаляется лист с наибольшим индексом. Так ремонт восстанавливает
    // допустимость, но не выбирает функцию по ценности.
    let mut leaf: Option<usize> = None;

    for index in 0..problem.len() {
        if genes[index] == 0 {
            continue;
        }
        let required_by_other = problem.features.iter().enumerate().any(|(other, feature)| {
            other != index && genes[other] == 1 && feature.deps.contains(&index)
        });
        if !required_by_other {
            leaf = Some(index);
        }
    }

    leaf.or_else(|| {
        genes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, gene)| **gene == 1)
            .map(|(index, _)| index)
    })
}

fn remove_with_dependents(problem: &Problem, genes: &mut [u8], index: usize) {
    genes[index] = 0;
    for next in 0..problem.len() {
        if genes[next] == 1 && problem.features[next].deps.contains(&index) {
            remove_with_dependents(problem, genes, next);
        }
    }
}

pub fn selected_names(problem: &Problem, genes: &[u8]) -> Vec<String> {
    problem
        .features
        .iter()
        .enumerate()
        .filter(|(index, _)| genes[*index] == 1)
        .map(|(_, feature)| feature.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::problem::Problem;

    fn sample_problem() -> Problem {
        Problem::from_file("data/features.json").expect("тестовые данные должны читаться")
    }

    #[test]
    fn repair_makes_random_solution_feasible() {
        let problem = sample_problem();
        let mut genes = vec![1; problem.len()];
        repair(&problem, &mut genes);
        let evaluation = evaluate_raw(&problem, &genes);
        assert!(evaluation.feasible);
    }

    #[test]
    fn empty_solution_is_feasible() {
        let problem = sample_problem();
        let genes = vec![0; problem.len()];
        assert!(evaluate_raw(&problem, &genes).feasible);
    }
}
