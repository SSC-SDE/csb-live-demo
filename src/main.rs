mod order_service;
mod storage;

use order_service::OrderService;
use storage::Storage;

fn main() {
    let mut storage = Storage::default();
    let mut service = OrderService::new(&mut storage);
    service.submit_order("order-101");
    println!("Stored orders: {:?}", storage.orders());
}
