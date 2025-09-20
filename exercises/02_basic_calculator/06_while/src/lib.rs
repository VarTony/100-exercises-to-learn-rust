// Перепиши функцию `factorial`, используя цикл `while`.
pub fn factorial(n: u32) -> u32 {
    // Макрос `todo!()` — это заглушка, которую компилятор
    // интерпретирует как «я вернусь к этому позже», и таким образом
    // подавляет ошибки типов.
    // При выполнении он вызывает панику.
    // todo!()
    if n <= 1 { return 1 }

    let mut n = n;
    let mut fucktorial = n;

    while n > 1 {
        n -= 1;
        fucktorial *= n;
    }
    return fucktorial as u32;
}

#[cfg(test)]
mod tests {
    use crate::factorial;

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
