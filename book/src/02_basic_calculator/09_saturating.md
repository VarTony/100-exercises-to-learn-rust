# Case-by-case behavior

`overflow-checks` is a blunt tool: it's a global setting that affects the whole program.\
It often happens that you want to handle integer overflows differently depending on the context: sometimes
wrapping is the right choice, other times panicking is preferable.

## `wrapping_` methods

You can opt into wrapping arithmetic on a per-operation basis by using the `wrapping_` methods[^method].\
For example, you can use `wrapping_add` to add two integers with wrapping:

```rust
let x = 255u8;
let y = 1u8;
let sum = x.wrapping_add(y);
assert_eq!(sum, 0);
```

## Методы `saturating_`

Альтернативный вариант — использовать **насыщающую арифметику** (*saturating arithmetic*) через методы `saturating_`.  
Вместо оборачивания такие операции возвращают минимальное или максимальное значение типа.

Пример:

```rust
let x = 255u8;
let y = 1u8;
let sum = x.saturating_add(y);
assert_eq!(sum, 255);
```

Так как `255 + 1 = 256`, что больше, чем `u8::MAX`, результатом становится `u8::MAX` (255).  
При недополнении происходит обратное: `0 - 1 = -1`, что меньше `u8::MIN`, поэтому результатом будет `u8::MIN` (0).

Важно: насыщающая арифметика не зависит от настройки профиля `overflow-checks`.  
Чтобы ею воспользоваться, нужно явно вызывать соответствующие методы.

[^method]: О методах можно думать как о функциях, «прикреплённых» к конкретному типу.  
Мы подробнее разберём методы (и их определение) в следующей главе.
