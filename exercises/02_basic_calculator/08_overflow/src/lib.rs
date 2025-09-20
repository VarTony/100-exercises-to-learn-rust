// Настрой профиль `dev`, чтобы при переполнении происходило «оборачивание» (wrap around).
// Загляни в документацию Cargo, чтобы найти правильный синтаксис:
// https://doc.rust-lang.org/cargo/reference/profiles.html
//
// По причинам, которые мы объясним позже, эта настройка должна быть сделана в `Cargo.toml`
// в корне репозитория, а не в `Cargo.toml` упражнения.

pub fn factorial(n: u32) -> u32 {
    let mut result = 1;
    for i in 1..=n {
        result *= i;
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::factorial;

    #[test]
    fn twentieth() {
        // 20! это 2432902008176640000, что слишком велико для хранения в `u32`
        // В профиле `dev` по умолчанию это вызовет панику при запуске `cargo test`
        // Нам нужно, чтобы вместо этого произошло «оборачивание» (wrap around)
        assert_eq!(factorial(20), 2_192_834_560);
        //                           ☝️
        // Большой числовой литерал с использованием подчёркиваний для улучшения читаемости!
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
