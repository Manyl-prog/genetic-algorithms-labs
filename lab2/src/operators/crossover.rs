use rand::Rng;

#[derive(Clone, Copy, Debug)]
pub enum CrossoverKind {
    OnePoint,
    Uniform,
}

pub fn apply<R: Rng + ?Sized>(
    kind: CrossoverKind,
    a: &[u8],
    b: &[u8],
    probability: f64,
    rng: &mut R,
) -> Vec<u8> {
    if rng.gen::<f64>() >= probability {
        return if rng.gen::<bool>() {
            a.to_vec()
        } else {
            b.to_vec()
        };
    }

    match kind {
        CrossoverKind::OnePoint => one_point(a, b, rng),
        CrossoverKind::Uniform => uniform(a, b, rng),
    }
}

fn one_point<R: Rng + ?Sized>(a: &[u8], b: &[u8], rng: &mut R) -> Vec<u8> {
    let point = rng.gen_range(1..a.len());
    let mut child = Vec::with_capacity(a.len());
    child.extend_from_slice(&a[..point]);
    child.extend_from_slice(&b[point..]);
    child
}

fn uniform<R: Rng + ?Sized>(a: &[u8], b: &[u8], rng: &mut R) -> Vec<u8> {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| if rng.gen::<bool>() { x } else { y })
        .collect()
}
