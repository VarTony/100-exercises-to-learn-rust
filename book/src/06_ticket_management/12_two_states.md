# Идентификаторы тикетов

Подумайте снова о нашей системе управления тикетами.  
Сейчас модель тикета выглядит так:

```rust
pub struct Ticket {
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status
}
```

Чего здесь не хватает? **Идентификатора**, чтобы уникально различать тикеты.  
Идентификатор должен быть уникальным для каждого тикета. Это можно гарантировать, генерируя его автоматически при создании нового тикета.

---

## Уточнение модели

Где хранить id?  
Можно добавить новое поле в структуру `Ticket`:

```rust
pub struct Ticket {
    pub id: TicketId,
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status
}
```

Но id нам неизвестен до создания тикета. Значит, он не может быть доступен сразу.  
Придётся сделать его опциональным:

```rust
pub struct Ticket {
    pub id: Option<TicketId>,
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status
}
```

Это тоже не лучший вариант — нам пришлось бы обрабатывать случай `None` при каждом получении тикета из хранилища,  
хотя после создания тикета id всегда должен существовать.

---

## Два состояния тикета

Лучшее решение — выделить два различных состояния тикета, представленных отдельными типами:  
`TicketDraft` и `Ticket`.

```rust
pub struct TicketDraft {
    pub title: TicketTitle,
    pub description: TicketDescription
}

pub struct Ticket {
    pub id: TicketId,
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status
}
```

- `TicketDraft` — это черновик тикета, который ещё не создан. У него нет id и статуса.
- `Ticket` — это уже созданный тикет. У него есть id и статус.

Так как каждое поле в `TicketDraft` и `Ticket` уже инкапсулирует свои ограничения,  
не придётся дублировать логику между двумя типами.
