# Перечисления могут хранить данные

```rust
enum Status {
    ToDo,
    InProgress,
    Done,
}
```

Наш `Status` — это так называемый **C-style enum**.  
Каждый вариант — это простая метка, что-то вроде именованной константы.  
Такие перечисления есть во многих языках: C, C++, Java, C#, Python и др.

Но в Rust перечисления могут гораздо больше: к каждому варианту можно **прикрепить данные**.

---

## Варианты с данными

Представим, что мы хотим хранить имя человека, который сейчас работает над задачей.  
Эта информация есть только у заявки «в работе». Для `ToDo` и `Done` она не нужна.

Мы можем смоделировать это, добавив поле `String` к варианту `InProgress`:

```rust
enum Status {
    ToDo,
    InProgress {
        assigned_to: String,
    },
    Done,
}
```

Теперь `InProgress` — это **структуроподобный вариант** (*struct-like variant*).  
Синтаксис такой же, как при объявлении структуры, только «встроен» внутрь `enum`.

---

## Доступ к данным варианта

Если попробовать обратиться к `assigned_to` напрямую:

```rust
let status: Status = /* */;

// Этот код не скомпилируется
println!("Assigned to: {}", status.assigned_to);
```

Компилятор остановит нас:

```text
error[E0609]: no field `assigned_to` on type `Status`
 --> src/main.rs:5:40
  |
5 |     println!("Assigned to: {}", status.assigned_to);
  |                                        ^^^^^^^^^^^ unknown field
```

Поле `assigned_to` специфично для варианта `InProgress`.  
Оно не существует у всех экземпляров `Status`.

Чтобы получить доступ к данным, нужно использовать **сопоставление с образцом** (`match`):

```rust
match status {
    Status::InProgress { assigned_to } => {
        println!("Assigned to: {}", assigned_to);
    },
    Status::ToDo | Status::Done => {
        println!("ToDo or Done");
    }
}
```

---

## Привязки (Bindings)

В шаблоне `Status::InProgress { assigned_to }` идентификатор `assigned_to` — это **привязка**.  
Мы **деструктурируем** вариант `Status::InProgress` и связываем его поле с новой переменной того же имени.

При желании можно дать переменной другое имя:

```rust
match status {
    Status::InProgress { assigned_to: person } => {
        println!("Assigned to: {}", person);
    },
    Status::ToDo | Status::Done => {
        println!("ToDo or Done");
    }
}
```

Таким образом, в Rust `enum` — это не просто набор меток, а мощный инструмент моделирования данных,  
позволяющий хранить разные типы информации прямо в вариантах.

