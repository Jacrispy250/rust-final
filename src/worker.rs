use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::dispatcher::Dispatcher;

const VERBOSE: bool = false;

pub fn start_worker_pool(
    worker_count: usize,
    dispatcher: Arc<Dispatcher>,
) -> Vec<thread::JoinHandle<()>> {
    let mut handles = Vec::new();

    for worker_id in 0..worker_count {
        let dispatcher_clone = Arc::clone(&dispatcher);

        let handle = thread::spawn(move || {
            loop {
                let task_option = dispatcher_clone.get_next_task();

                match task_option {
                    Some(task) => {
                        if VERBOSE {
                            println!(
                                "Worker {} processing task {} ({:?}) for {} ms",
                                worker_id,
                                task.id,
                                task.kind,
                                task.duration
                            );
                        }

                        thread::sleep(Duration::from_millis(task.duration));

                        if VERBOSE {
                            println!("Worker {} completed task {}", worker_id, task.id);
                        }
                    }
                    None => {
                        if VERBOSE {
                            println!("Worker {} found no more tasks. Shutting down.", worker_id);
                        }
                        break;
                    }
                }
            }
        });

        handles.push(handle);
    }

    handles
}