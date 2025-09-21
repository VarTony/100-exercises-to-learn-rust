# Компактные ветвления

Твоё решение предыдущего упражнения, скорее всего, выглядело так:

```rust
impl Ticket {
    pub fn assigned_to(&self) -> &str {
        match &self.status {
            Status::InProgress { assigned_to } => assigned_to,
            Status::Done | Status::ToDo => {
                panic!(
                    "Only `In-Progress` tickets can be \
                    assigned to someone"
                )
            }
        }
    }
}
```

Нас интересует только вариант `Status::InProgress`.  
Обязательно ли перечислять все остальные?

Rust предлагает более компактные конструкции!

---

## `if let`

Конструкция `if let` позволяет сопоставлять только один вариант `enum`,  
не требуя обработки остальных.

Пример упрощения метода `assigned_to`:

```rust
impl Ticket {
    pub fn assigned_to(&self) -> &str {
        if let Status::InProgress { assigned_to } = &self.status {
            assigned_to
        } else {
            panic!(
                "Only `In-Progress` tickets can be assigned to someone"
            );
        }
    }
}
```

---

## `let/else`

Если ветка `else` приводит к раннему выходу (а `panic!` — это тоже ранний выход!),  
можно использовать конструкцию `let/else`:

```rust
impl Ticket {
    pub fn assigned_to(&self) -> &str {
        let Status::InProgress { assigned_to } = &self.status else {
            panic!(
                "Only `In-Progress` tickets can be assigned to someone"
            );
        };
        assigned_to
    }
}
```

Этот синтаксис позволяет деструктурировать данные и объявить переменные без лишнего уровня вложенности:  
переменная появляется на том же уровне отступа, что и предыдущий код.

---

## Стиль

И `if let`, и `let/else` — идиоматические конструкции Rust.  
Используй их, когда они делают код короче и понятнее.

Но не увлекайся: когда нужна полная обработка всех случаев, всегда есть `match`.
