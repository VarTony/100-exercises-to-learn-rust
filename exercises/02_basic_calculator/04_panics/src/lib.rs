/// Заданы начальная и конечная точки пути и время, за которое этот путь был пройден.
/// Вычислите среднюю скорость движения.
fn speed(start: u32, end: u32, time_elapsed: u32) -> u32 {
    if time_elapsed == 0 {
        panic!("The journey took no time at all. That's impossible!")
    }
    // TODO: Panic with a custom message if `time_elapsed` is 0

    (end - start) / time_elapsed
}

#[cfg(test)]
mod tests {
    use crate::speed;

    #[test]
    fn case1() {
        assert_eq!(speed(0, 10, 10), 1);
    }

    #[test]
    // 👇 С помощью аннотации `#[should_panic]` мы можем утверждать, что ожидаем панику в коде,
    //    который тестируется. Мы также можем проверить сообщение паники, используя параметр `expected`.
    //    Всё это часть встроенного в Rust тестового фреймворка!
    #[should_panic(expected = "The journey took no time at all. That's impossible!")]
    fn by_zero() {
        speed(0, 10, 0);
    }
}
