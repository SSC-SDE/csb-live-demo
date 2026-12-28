use crate::order_policy::accepts_order;
use crate::storage::Storage;

pub struct OrderService<'a> {
    storage: &'a mut Storage,
}

impl<'a> OrderService<'a> {
    pub fn new(storage: &'a mut Storage) -> Self {
        Self { storage }
    }

    pub fn submit_order(&mut self, order: &str) -> bool {
        if !accepts_order(order) {
            return false;
        }

        self.storage.save_order(order);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_orders_are_saved_immediately_in_order() {
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut storage);
        assert!(service.submit_order("first"));
        assert!(service.submit_order("second"));
        assert_eq!(storage.orders(), ["first", "second"]);
    }

    #[test]
    fn blank_orders_do_not_reach_storage() {
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut storage);
        assert!(!service.submit_order(""));
        assert!(!service.submit_order(" \t"));
        assert!(storage.orders().is_empty());
    }
}
