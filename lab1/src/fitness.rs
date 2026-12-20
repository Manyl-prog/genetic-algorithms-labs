use std::f64::consts::{E, PI};

/// Функция Экли. Глобальный минимум: f(0, ..., 0) = 0.
pub fn ackley(x: &[f64]) -> f64 {
    let d = x.len() as f64;
    let sum_sq: f64 = x.iter().map(|v| v * v).sum();
    let sum_cos: f64 = x.iter().map(|v| (2.0 * PI * v).cos()).sum();

    -20.0 * (-0.2 * (sum_sq / d).sqrt()).exp() - (sum_cos / d).exp() + 20.0 + E
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_minimum_is_zero() {
        let x = vec![0.0; 9];
        assert!(ackley(&x).abs() < 1e-12);
    }

    #[test]
    fn nearby_point_is_positive() {
        assert!(ackley(&vec![0.1; 9]) > 0.0);
    }
}
