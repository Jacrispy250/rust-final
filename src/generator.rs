 
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::task::{Task, TaskType};

pub fn generate_tasks(count: usize, seed: u64) -> Vec<Task> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut tasks = Vec::new();

    let mut current_arrival_time = 0;

    for id in 0..count {
        let kind = if rng.gen_bool(0.5) {
            TaskType::CPU
        } else {
            TaskType::IO
        };

        let duration = match kind {
            TaskType::CPU => rng.gen_range(80..200),
            TaskType::IO => rng.gen_range(40..120),
        };

        current_arrival_time += rng.gen_range(1..10);

        tasks.push(Task {
            id,
            arrival_time: current_arrival_time,
            kind,
            duration,
        });
    }

    tasks
}