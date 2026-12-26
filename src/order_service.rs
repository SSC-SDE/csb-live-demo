use crate::order_queue::OrderQueue;

pub struct OrderService<'a> {
    queue: &'a mut OrderQueue,
}

impl<'a> OrderService<'a> {
    pub fn new(queue: &'a mut OrderQueue) -> Self {
        Self { queue }
    }

    pub fn submit_order(&mut self, order: &str) {
        self.queue.enqueue(order);
    }
}
