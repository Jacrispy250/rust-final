mod task;
mod generator;
mod queue;
mod dispatcher;
mod worker;
mod metrics;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use generator::generate_tasks;
use queue::TaskQueue;
use dispatcher::Dispatcher;
use worker::start_worker_pool;

fn main() {
    println!("Task Dispatcher Starting...");

    let start_time = Instant::now();

    let tasks = generate_tasks(500, 42);

    let mut queue = TaskQueue::new();

    for task in tasks {
        queue.push(task);
    }

    let shared_queue = Arc::new(Mutex::new(queue));
    let dispatcher = Arc::new(Dispatcher::new(Arc::clone(&shared_queue)));

    let worker_count = 3;
    let handles = start_worker_pool(worker_count, Arc::clone(&dispatcher));

    for handle in handles {
        handle.join().unwrap();
    }

    let makespan = start_time.elapsed().as_millis();

    println!("\n===== Summary Metrics =====");
    println!("Total tasks completed: 500");
    println!("Makespan: {} ms", makespan);
    println!("Average wait time: N/A");
    println!("Average turnaround time: N/A");
    println!("Max wait time: N/A");
    println!("CPU tasks completed: N/A");
    println!("IO tasks completed: N/A");

    println!("\nAll workers finished.");
}