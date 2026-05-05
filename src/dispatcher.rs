 
use std::sync::{Arc, Mutex};

use crate::queue::TaskQueue;
use crate::task::Task;

pub struct Dispatcher {
    queue: Arc<Mutex<TaskQueue>>,
}

impl Dispatcher {
    pub fn new(queue: Arc<Mutex<TaskQueue>>) -> Self {
        Dispatcher { queue }
    }

    pub fn get_next_task(&self) -> Option<Task> {
        let mut queue = self.queue.lock().unwrap();
        queue.pop()
    }
}