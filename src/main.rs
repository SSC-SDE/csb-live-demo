mod order_policy;
mod order_service;
mod storage;

use order_service::OrderService;
use storage::Storage;

fn main() {
    let mut storage = Storage::default();
    let mut service = OrderService::new(&mut storage);
    let blank_accepted = service.submit_order(" ");
    let valid_accepted = service.submit_order("order-101");
    println!("Blank order accepted: {blank_accepted}");
    println!("Valid order accepted: {valid_accepted}");
    println!("Stored orders: {:?}", storage.orders());
}
