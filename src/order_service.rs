use crate::storage::Storage;

pub struct OrderService<'a> {
    storage: &'a mut Storage,
}

impl<'a> OrderService<'a> {
    pub fn new(storage: &'a mut Storage) -> Self {
        Self { storage }
    }

    pub fn submit_order(&mut self, order: &str) {
        self.storage.save_order(order);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submission_saves_immediately_and_preserves_order() {
        let mut storage = Storage::default();
        let mut service = OrderService::new(&mut storage);
        service.submit_order("first");
        service.submit_order("second");
        assert_eq!(storage.orders(), ["first", "second"]);
    }
}
