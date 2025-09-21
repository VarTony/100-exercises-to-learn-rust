# Перегрузка операторов

Теперь, когда у нас есть базовое понимание трейтов, вернёмся к теме **перегрузки операторов**.  
Перегрузка операторов — это возможность задать своё поведение для операторов вроде `+`, `-`, `*`, `/`, `==`, `!=` и других.

## Операторы — это трейты

В Rust операторы реализованы через трейты.  
Для каждого оператора существует соответствующий трейт, который определяет его поведение.  
Реализовав этот трейт для своего типа, ты **разблокируешь** возможность использовать соответствующий оператор.

Например, трейт [`PartialEq`](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html) определяет поведение операторов  
`==` и `!=`:

```rust
// Определение трейта `PartialEq` из стандартной библиотеки Rust
// (Немного упрощено для наглядности)
pub trait PartialEq {
    // Обязательный метод
    //
    // `Self` — это ключевое слово Rust,
    // означающее "тип, который реализует трейт"
    fn eq(&self, other: &Self) -> bool;

    // Предоставленный метод
    fn ne(&self, other: &Self) -> bool { ... }
}
```

Когда ты пишешь `x == y`, компилятор ищет реализацию трейта `PartialEq` для типов `x` и `y`  
и подставляет вместо этого `x.eq(y)`. Это просто синтаксический сахар!

Соответствие операторов и трейтов:

| Оператор                 | Трейт                                                                  |
| ------------------------ | ---------------------------------------------------------------------- |
| `+`                      | [`Add`](https://doc.rust-lang.org/std/ops/trait.Add.html)              |
| `-`                      | [`Sub`](https://doc.rust-lang.org/std/ops/trait.Sub.html)              |
| `*`                      | [`Mul`](https://doc.rust-lang.org/std/ops/trait.Mul.html)              |
| `/`                      | [`Div`](https://doc.rust-lang.org/std/ops/trait.Div.html)              |
| `%`                      | [`Rem`](https://doc.rust-lang.org/std/ops/trait.Rem.html)              |
| `==` и `!=`              | [`PartialEq`](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html)  |
| `<`, `>`, `<=`, `>=`     | [`PartialOrd`](https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html)|

Арифметические операторы находятся в модуле [`std::ops`](https://doc.rust-lang.org/std/ops/index.html),  
а операторы сравнения — в [`std::cmp`](https://doc.rust-lang.org/std/cmp/index.html).

## Реализации по умолчанию

Комментарий к `PartialEq::ne` говорит, что "`ne` — это предоставленный метод".  
Это значит, что в определении трейта `PartialEq` есть **реализация по умолчанию** — тот самый блок `{ ... }`, опущенный в примере.

Если раскрыть его, получится:

```rust
pub trait PartialEq {
    fn eq(&self, other: &Self) -> bool;

    fn ne(&self, other: &Self) -> bool {
        !self.eq(other)
    }
}
```

Как и ожидается: `ne` — это просто отрицание `eq`.  
Так как есть реализация по умолчанию, при реализации трейта достаточно определить только `eq`:

```rust
struct WrappingU8 {
    inner: u8,
}

impl PartialEq for WrappingU8 {
    fn eq(&self, other: &WrappingU8) -> bool {
    self.inner == other.inner
}

    // `ne` можно не реализовывать
}
```

Тем не менее ты не обязан использовать реализацию по умолчанию.  
Можно её переопределить:

```rust
struct MyType;

impl PartialEq for MyType {
fn eq(&self, other: &MyType) -> bool {
// Своя реализация
}

    fn ne(&self, other: &MyType) -> bool {
        // Своя реализация
    }
}
