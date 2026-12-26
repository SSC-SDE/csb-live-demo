#[derive(Default)]
pub struct Storage {
    orders: Vec<String>,
}

impl Storage {
    pub fn save_order(&mut self, order: &str) {
        self.orders.push(order.to_owned());
    }

    pub fn orders(&self) -> &[String] {
        &self.orders
    }
}
