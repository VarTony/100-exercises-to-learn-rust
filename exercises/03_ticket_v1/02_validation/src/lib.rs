struct Ticket {
    title: String,
    description: String,
    status: String,
}

impl Ticket {
    // TODO: реализуйте функцию `new`.
    //  Нужно выполнить следующие требования:
    //   - Допустимы только статусы `To-Do`, `In Progress` и `Done`.
    //   - Поля `title` и `description` не должны быть пустыми.
    //   - Длина `title` должна быть не более 50 байт.
    //   - Длина `description` должна быть не более 500 байт.
    //  Метод должен вызывать `panic!`, если какое-либо из требований не выполнено.
    //  Тексты сообщений для `panic!` можно найти в тестах.
    //
    // Вам придётся использовать то, что вы изучили в предыдущих упражнениях,
    // а также некоторые методы `String`. Воспользуйтесь документацией стандартной библиотеки Rust,
    // чтобы найти наиболее подходящие варианты -> https://doc.rust-lang.org/std/string/struct.String.html
    fn new(title: String, description: String, status: String) -> Self {
        if title.len() == 0 {
            panic!("Title cannot be empty");
        } else if description.len() == 0 {
            panic!("Description cannot be empty");
        } else if title.len() > 50 {
            panic!("Title cannot be longer than 50 bytes");
        } else if description.len() > 500 {
            panic!("Description cannot be longer than 500 bytes");
        } else if !["To-Do", "In Progress", "Done"].contains(&status.as_str()) {
            panic!("Only `To-Do`, `In Progress`, and `Done` statuses are allowed");
        }

        Self {
            title,
            description,
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{overly_long_description, overly_long_title, valid_description, valid_title};

    #[test]
    #[should_panic(expected = "Title cannot be empty")]
    fn title_cannot_be_empty() {
        Ticket::new("".into(), valid_description(), "To-Do".into());
    }

    #[test]
    #[should_panic(expected = "Description cannot be empty")]
    fn description_cannot_be_empty() {
        Ticket::new(valid_title(), "".into(), "To-Do".into());
    }

    #[test]
    #[should_panic(expected = "Title cannot be longer than 50 bytes")]
    fn title_cannot_be_longer_than_fifty_chars() {
        Ticket::new(overly_long_title(), valid_description(), "To-Do".into());
    }

    #[test]
    #[should_panic(expected = "Description cannot be longer than 500 bytes")]
    fn description_cannot_be_longer_than_500_chars() {
        Ticket::new(valid_title(), overly_long_description(), "To-Do".into());
    }

    #[test]
    #[should_panic(expected = "Only `To-Do`, `In Progress`, and `Done` statuses are allowed")]
    fn status_must_be_valid() {
        Ticket::new(valid_title(), valid_description(), "Funny".into());
    }

    #[test]
    fn done_is_allowed() {
        Ticket::new(valid_title(), valid_description(), "Done".into());
    }

    #[test]
    fn in_progress_is_allowed() {
        Ticket::new(valid_title(), valid_description(), "In Progress".into());
    }
}
