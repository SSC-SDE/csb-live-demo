use crate::order_policy::accepts_order;
use crate::storage::Storage;

#[derive(Debug, PartialEq, Eq)]
pub struct BlankOrder;

pub struct OrderService<'a> {
    storage: &'a mut Storage,
}

impl<'a> OrderService<'a> {
    pub fn new(storage: &'a mut Storage) -> Self {
        Self { storage }
    }

    pub fn submit_order(&mut self, order: &str) -> Result<(), BlankOrder> {
        if !accepts_order(order) {
            return Err(BlankOrder);
        }

        self.storage.save_order(order);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_orders_are_saved_immediately_in_order() {
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut storage);
        assert_eq!(service.submit_order("first"), Ok(()));
        assert_eq!(service.submit_order("second"), Ok(()));
        assert_eq!(storage.orders(), ["first", "second"]);
    }

    #[test]
    fn blank_orders_do_not_reach_storage() {
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut storage);
        assert_eq!(service.submit_order(""), Err(BlankOrder));
        assert_eq!(service.submit_order(" \t"), Err(BlankOrder));
        assert!(storage.orders().is_empty());
    }
}
