pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
    components: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        todo!()
    }

    pub fn find(&mut self, x: usize) -> usize {
        todo!()
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
        todo!()
    }

    pub fn connected(&mut self, a: usize, b: usize) -> bool {
        todo!()
    }

    pub fn count(&self) -> usize {
        todo!()
    }
}

pub fn count_components(n: usize, edges: &[(usize, usize)]) -> usize {
    todo!()
}
