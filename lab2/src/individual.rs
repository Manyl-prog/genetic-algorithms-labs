#[derive(Clone, Debug)]
pub struct Individual {
    pub genes: Vec<u8>,
    pub fitness: f64,
}

impl Individual {
    pub fn new(genes: Vec<u8>, fitness: f64) -> Self {
        Self { genes, fitness }
    }
}
