use rand::Rng;

/// Арифметический кроссовер: потомок является выпуклой комбинацией родителей.
/// Один коэффициент alpha выбирается на всю хромосому, чтобы сохранить
/// геометрический смысл смешивания двух вещественных векторов.
pub fn arithmetic<R: Rng + ?Sized>(
    a: &[f64],
    b: &[f64],
    probability: f64,
    rng: &mut R,
) -> Vec<f64> {
    if rng.gen::<f64>() >= probability {
        return if rng.gen::<bool>() {
            a.to_vec()
        } else {
            b.to_vec()
        };
    }

    let alpha = rng.gen_range(0.0..=1.0);
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| alpha * x + (1.0 - alpha) * y)
        .collect()
}
