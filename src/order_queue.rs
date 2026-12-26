use std::collections::VecDeque;

#[derive(Default)]
pub struct OrderQueue {
    orders: VecDeque<String>,
}

impl OrderQueue {
    pub fn enqueue(&mut self, order: &str) {
        self.orders.push_back(order.to_owned());
    }

    pub fn dequeue(&mut self) -> Option<String> {
        self.orders.pop_front()
    }
}
