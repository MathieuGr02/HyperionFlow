#[derive(Debug)]
pub struct Batch<T> {
    id: usize,
    data: Vec<T>,
}

impl<T> Batch<T> {
    pub fn get_id(&self) -> &usize {
        &self.id
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
