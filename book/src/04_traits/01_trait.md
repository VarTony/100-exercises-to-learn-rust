# Трейты

Давай снова посмотрим на наш тип `Ticket`:

```rust
pub struct Ticket {
    title: String,
    description: String,
    status: String,
}
```

Все наши тесты до этого момента проверяли значения через поля `Ticket`:

```rust
assert_eq!(ticket.title(), "A new title");
```

А что если мы захотим сравнивать два экземпляра `Ticket` напрямую?

```rust
let ticket1 = Ticket::new(/* ... */);
let ticket2 = Ticket::new(/* ... */);
ticket1 == ticket2
```

Компилятор остановит нас:

```text
error[E0369]: binary operation `==` cannot be applied to type `Ticket`
  --> src/main.rs:18:13
   |
18 |     ticket1 == ticket2
   |     ------- ^^ ------- Ticket
   |     |
   |     Ticket
   |
note: an implementation of `PartialEq` might be missing for `Ticket`
```

`Ticket` — это новый тип. По умолчанию у него **нет никакого поведения**.  
Rust не станет «догадаться», как сравнивать два экземпляра `Ticket`, только потому что они содержат `String`.

Зато компилятор мягко подсказывает нам направление: возможно, не хватает реализации трейта `PartialEq`.  
`PartialEq` — это **трейt**!

## Что такое трейты?

Трейты — это способ Rust определять **интерфейсы**.  
Трейт задаёт набор методов, которые тип обязан реализовать, чтобы соответствовать его контракту.

### Определение трейта

Синтаксис для объявления трейта выглядит так:

```rust
trait <TraitName> {
    fn <method_name>(<parameters>) -> <return_type>;
}
```

Например, мы можем определить трейт `MaybeZero`, который требует реализовать метод `is_zero`:

```rust
trait MaybeZero {
    fn is_zero(self) -> bool;
}
```

### Реализация трейта

Чтобы реализовать трейт для типа, мы используем ключевое слово `impl`, как и для обычных[^inherent] методов,  
но синтаксис будет немного отличаться:

```rust
impl <TraitName> for <TypeName> {
    fn <method_name>(<parameters>) -> <return_type> {
        // тело метода
    }
}
```

Пример: реализуем трейт `MaybeZero` для кастомного числа `WrappingU32`:

```rust
pub struct WrappingU32 {
    inner: u32,
}

impl MaybeZero for WrappingU32 {
    fn is_zero(self) -> bool {
        self.inner == 0
    }
}
```

### Вызов метода трейта

Методы трейта вызываются через оператор `.`, так же как и обычные методы:

```rust
let x = WrappingU32 { inner: 5 };
assert!(!x.is_zero());
```

Чтобы вызвать метод трейта, должны выполняться два условия:

- Тип должен реализовывать этот трейт.
- Трейт должен находиться в области видимости.

Для второго условия иногда нужно добавить `use`:

```rust
use crate::MaybeZero;
```

Это не требуется, если:

- Трейт определён в том же модуле, где происходит вызов.
- Трейт входит в **prelude** стандартной библиотеки.  
  Prelude — это набор трейтов и типов, которые автоматически импортируются в любую программу на Rust.  
  По сути, в начале каждого модуля Rust неявно добавляется `use std::prelude::*;`.

Полный список трейтов и типов из prelude можно найти в  
[документации Rust](https://doc.rust-lang.org/std/prelude/index.html).

[^inherent]: Метод, определённый напрямую у типа (без трейта), называется **собственным методом** (*inherent method*).
