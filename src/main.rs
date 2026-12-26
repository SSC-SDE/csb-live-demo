mod order_queue;
mod order_service;
mod order_worker;
mod storage;

use order_queue::OrderQueue;
use order_service::OrderService;
use order_worker::OrderWorker;
use storage::Storage;

fn main() {
    let mut queue = OrderQueue::default();
    let mut storage = Storage::default();
    OrderService::new(&mut queue).submit_order("order-101");
    println!("Before worker: {:?}", storage.orders());
    if OrderWorker::new(&mut queue, &mut storage).process_next() {
        println!("After worker: {:?}", storage.orders());
    } else {
        println!("No order to process");
    }
}
