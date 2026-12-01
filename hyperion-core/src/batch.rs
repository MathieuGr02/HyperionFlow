#[derive(Debug)]
pub struct BatchId(usize);

#[derive(Debug)]
pub struct Batch {
    batch_id: BatchId,
    data: Vec,
}
