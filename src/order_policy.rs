pub(super) fn accepts_order(order: &str) -> bool {
    !order.trim().is_empty()
}
