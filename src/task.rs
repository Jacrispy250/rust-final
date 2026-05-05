 
#[derive(Clone, Debug)]
pub enum TaskType {
    CPU,
    IO,
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: usize,
    pub arrival_time: u64,
    pub kind: TaskType,
    pub duration: u64,
}