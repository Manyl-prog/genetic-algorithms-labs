use rand::Rng;

/// Битовая мутация: каждый ген с заданной вероятностью меняет значение.
pub fn bit_flip<R: Rng + ?Sized>(genes: &mut [u8], probability_per_gene: f64, rng: &mut R) {
    for gene in genes.iter_mut() {
        if rng.gen::<f64>() < probability_per_gene {
            *gene = 1 - *gene;
        }
    }
}

/// Мутация обменом: с заданной вероятностью снимает одну функцию и добавляет другую.
pub fn swap_inclusion<R: Rng + ?Sized>(genes: &mut [u8], probability: f64, rng: &mut R) {
    if rng.gen::<f64>() >= probability {
        return;
    }

    let selected: Vec<usize> = genes
        .iter()
        .enumerate()
        .filter(|(_, gene)| **gene == 1)
        .map(|(index, _)| index)
        .collect();
    let rejected: Vec<usize> = genes
        .iter()
        .enumerate()
        .filter(|(_, gene)| **gene == 0)
        .map(|(index, _)| index)
        .collect();

    if selected.is_empty() || rejected.is_empty() {
        bit_flip(genes, 1.0 / genes.len() as f64, rng);
        return;
    }

    let off = selected[rng.gen_range(0..selected.len())];
    let on = rejected[rng.gen_range(0..rejected.len())];
    genes[off] = 0;
    genes[on] = 1;
}
