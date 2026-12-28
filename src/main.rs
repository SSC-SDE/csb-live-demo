mod order_policy;
mod order_service;
mod storage;

use order_service::OrderService;
use storage::Storage;

fn main() {
    let mut storage = Storage::default();
    let mut service = OrderService::new(&mut storage);
    let blank_result = service.submit_order(" ");
    let valid_result = service.submit_order("order-101");
    println!("Blank order: {blank_result:?}");
    println!("Valid order: {valid_result:?}");
    println!("Stored orders: {:?}", storage.orders());
}
