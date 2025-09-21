// Определите структуру с именем `Order` со следующими полями:
// - `price`, целое без знака
// - `quantity`, целое без знака
//
// У неё также должен быть метод с именем `is_available`, который возвращает `true`,
// если количество больше 0, иначе `false`.

struct Order {
    price: usize,
    quantity: usize
}

impl Order {
    fn is_available(&self) -> bool {
        self.quantity > 0
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_is_available() {
        let order = Order {
            price: 100,
            quantity: 10,
        };
        assert!(order.is_available());
    }

    #[test]
    fn test_order_is_not_available() {
        let order = Order {
            price: 100,
            quantity: 0,
        };
        assert!(!order.is_available());
    }
}
