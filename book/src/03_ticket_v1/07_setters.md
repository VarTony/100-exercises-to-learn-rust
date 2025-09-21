# Мутабельные ссылки

Твои методы-доступы теперь должны выглядеть так:

```rust
impl Ticket {
    pub fn title(&self) -> &String {
        &self.title
    }

    pub fn description(&self) -> &String {
        &self.description
    }

    pub fn status(&self) -> &String {
        &self.status
    }
}
```

Пара `&` в нужных местах решила проблему!  
Теперь у нас есть способ обращаться к полям `Ticket`, не «съедая» сам объект.  
Давай посмотрим, как можно дополнить структуру `Ticket` методами-**сеттеры**.

## Сеттеры

Сеттеры позволяют изменять значения приватных полей `Ticket`, сохраняя инварианты  
(например, нельзя установить пустой заголовок).

Есть два распространённых способа реализовать сеттеры в Rust:

- принимая `self` как аргумент;
- принимая `&mut self` как аргумент.

### Принимая `self`

Первый подход выглядит так:

```rust
impl Ticket {
    pub fn set_title(mut self, new_title: String) -> Self {
        // Валидация нового заголовка [...]
        self.title = new_title;
        self
    }
}
```

Метод забирает владение `self`, меняет поле и возвращает изменённый экземпляр.  
Используется это так:

```rust
let ticket = Ticket::new(
    "Title".into(), 
    "Description".into(), 
    "To-Do".into()
);
let ticket = ticket.set_title("New title".into());
```

Поскольку `set_title` забирает владение, результат нужно присвоить переменной.  
Здесь мы воспользовались **затенением переменной**: новое объявление `ticket` скрывает старое.  
Это распространённый паттерн в Rust.

Такой вариант особенно удобен для цепочек изменений:

```rust
let ticket = ticket
    .set_title("New title".into())
    .set_description("New description".into())
    .set_status("In Progress".into());
```

### Принимая `&mut self`

Второй способ использует мутабельную ссылку:

```rust
impl Ticket {
    pub fn set_title(&mut self, new_title: String) {
        // Валидация нового заголовка [...]
        self.title = new_title;
    }
}
```

Метод получает мутабельную ссылку, меняет поле и ничего не возвращает.  
Пример использования:

```rust
let mut ticket = Ticket::new(
"Title".into(),
"Description".into(),
"To-Do".into()
);
ticket.set_title("New title".into());

// Теперь можно использовать изменённый ticket
```

Здесь владение остаётся у вызывающего кода,  
поэтому исходный `ticket` всё ещё доступен.  
Важно: переменная должна быть объявлена как `mut`, так как мы берём мутабельную ссылку.

Минус `&mut`-сеттеров в том, что нельзя выстраивать цепочки вызовов:  
каждый сеттер вызывается отдельно:

```rust
ticket.set_title("New title".into());
ticket.set_description("New description".into());
ticket.set_status("In Progress".into());
```