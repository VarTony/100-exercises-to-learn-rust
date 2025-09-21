# Перечисления (Enumerations)

Если вспомнить валидацию из [предыдущей главы](../03_ticket_v1/02_validation.md),  
у заявки есть всего несколько допустимых статусов: `To-Do`, `InProgress` и `Done`.  
Однако это никак не видно в коде: поле `status` в структуре `Ticket` и параметр `status` в методе `new`
имеют тип `String`:

```rust
#[derive(Debug, PartialEq)]
pub struct Ticket {
title: String,
description: String,
status: String,
}

impl Ticket {
pub fn new(
title: String,
description: String,
status: String
) -> Self {
// [...]
}
}
```

В обоих случаях мы используем `String` для представления статуса.  
`String` — слишком общий тип: он не отражает того факта, что поле `status` имеет строго ограниченный набор значений.  
Хуже того: вызывающий метод `Ticket::new` узнает о неверном статусе только **во время выполнения**.

Мы можем сделать лучше, используя **перечисления**.

---

## `enum`

Перечисление — это тип, который может принимать фиксированный набор значений, называемых **вариантами**.  
В Rust перечисления объявляются с помощью ключевого слова `enum`:

```rust
enum Status {
    ToDo,
    InProgress,
    Done,
}
```

`enum`, так же как и `struct`, определяет **новый тип** в Rust.

