use rand::Rng;
use rand_distr::{Distribution, Normal};

/// Гауссовская мутация: к выбранному гену прибавляется N(0, sigma^2).
/// После мутации координата проецируется на допустимый интервал.
pub fn gaussian<R: Rng + ?Sized>(
    genes: &mut [f64],
    probability_per_gene: f64,
    sigma: f64,
    lower: f64,
    upper: f64,
    rng: &mut R,
) {
    if sigma == 0.0 {
        for gene in genes.iter_mut() {
            *gene = gene.clamp(lower, upper);
        }
        return;
    }

    let normal = Normal::new(0.0, sigma).expect("sigma проверяется в конфигурации");
    for gene in genes.iter_mut() {
        if rng.gen::<f64>() < probability_per_gene {
            *gene += normal.sample(rng);
        }
        *gene = gene.clamp(lower, upper);
    }
}
