use crate::constraints::evaluate_raw;
use crate::problem::Problem;

/// Жадная эвристика: функции рассматриваются по убыванию удельной ценности.
/// Функция добавляется вместе с недостающими зависимостями, только если
/// бюджет и срок по-прежнему соблюдены. Уже принятые функции не удаляются.
pub fn greedy(problem: &Problem) -> Vec<u8> {
    let mut order: Vec<usize> = (0..problem.len()).collect();
    order.sort_by(|&a, &b| {
        let fa = &problem.features[a];
        let fb = &problem.features[b];
        let sa = fa.value as f64 / (fa.cost + fa.duration).max(1) as f64;
        let sb = fb.value as f64 / (fb.cost + fb.duration).max(1) as f64;
        sb.total_cmp(&sa)
    });

    let mut genes = vec![0u8; problem.len()];
    for index in order {
        let mut candidate = genes.clone();
        include_with_dependencies(problem, &mut candidate, index);
        let evaluation = evaluate_raw(problem, &candidate);
        if evaluation.feasible
            && evaluation.cost <= problem.budget
            && evaluation.duration <= problem.max_duration
        {
            genes = candidate;
        }
    }
    genes
}

fn include_with_dependencies(problem: &Problem, genes: &mut [u8], index: usize) {
    if genes[index] == 1 {
        return;
    }
    for &dep in &problem.features[index].deps {
        include_with_dependencies(problem, genes, dep);
    }
    genes[index] = 1;
}
