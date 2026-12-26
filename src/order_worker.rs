use crate::order_queue::OrderQueue;
use crate::storage::Storage;

pub struct OrderWorker<'a> {
    queue: &'a mut OrderQueue,
    storage: &'a mut Storage,
}

impl<'a> OrderWorker<'a> {
    pub fn new(queue: &'a mut OrderQueue, storage: &'a mut Storage) -> Self {
        Self { queue, storage }
    }

    pub fn process_next(&mut self) -> bool {
        if let Some(order) = self.queue.dequeue() {
            self.storage.save_order(&order);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order_service::OrderService;

    #[test]
    fn submission_waits_for_worker_and_preserves_fifo_order() {
        let mut queue = OrderQueue::default();
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut queue);
        service.submit_order("first");
        service.submit_order("second");
        assert!(storage.orders().is_empty());
        let mut worker = OrderWorker::new(&mut queue, &mut storage);
        assert!(worker.process_next());
        assert!(worker.process_next());
        assert!(!worker.process_next());
        assert_eq!(storage.orders(), ["first", "second"]);
    }
}
