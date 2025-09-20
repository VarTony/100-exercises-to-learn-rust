pub fn factorial(n: u32) -> u32 {
    let mut result:u32 = 1;

    for i in 1..=n {
        // Используй saturating multiplication, чтобы остановиться на максимальном значении `u32`,
        // вместо переполнения и «оборачивания» (wrap around)
        // Фиксирует максимум в зависимости от типа числа, в данном случае u32, а значит 4 294 967 295
        result = result.saturating_mul(i);
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::factorial;

    #[test]
    fn twentieth() {
        assert_eq!(factorial(20), u32::MAX);
    }

    #[test]
    fn first() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn second() {
        assert_eq!(factorial(1), 1);
    }

    #[test]
    fn third() {
        assert_eq!(factorial(2), 2);
    }

    #[test]
    fn fifth() {
        assert_eq!(factorial(5), 120);
    }
}
