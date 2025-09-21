# Циклы, часть 1: `while`

Реализация функции `factorial` до этого была основана на рекурсии.  
Это может показаться естественным, если у тебя есть опыт в функциональном программировании.  
Или, наоборот, непривычным, если ты привык к более императивным языкам, таким как C или Python.

Давай посмотрим, как реализовать ту же функциональность с помощью **цикла**.

## Цикл `while`

Цикл `while` выполняет блок кода до тех пор, пока условие остаётся истинным.  
Общий синтаксис:

```rust
while <условие> {
    // код для выполнения
}
```

Например, можно просуммировать числа от 1 до 5:

```rust
let sum = 0;
let i = 1;
// "пока i меньше или равно 5"
while i <= 5 {
    // `+=` это сокращение для `sum = sum + i`
    sum += i;
    i += 1;
}
```

Этот код будет увеличивать `i` на 1 и добавлять его к `sum`, пока `i` не станет больше 5.

## Ключевое слово `mut`

Пример выше в таком виде не скомпилируется. Ты получишь ошибку:

```text
error[E0384]: cannot assign twice to immutable variable `sum`
--> src/main.rs:7:9
|
2 |     let sum = 0;
|         ---
|         |
|         first assignment to `sum`
|         help: consider making this binding mutable: `mut sum`
...
7 |         sum += i;
|         ^^^^^^^^ cannot assign twice to immutable variable

error[E0384]: cannot assign twice to immutable variable `i`
--> src/main.rs:8:9
|
3 |     let i = 1;
|         -
|         |
|         first assignment to `i`
|         help: consider making this binding mutable: `mut i`
...
8 |         i += 1;
|         ^^^^^^ cannot assign twice to immutable variable
```

Это потому, что переменные в Rust по умолчанию **неизменяемые**.  
После присвоения их значение менять нельзя.

Если нужно разрешить изменения, объяви переменную как **mutable** с помощью ключевого слова `mut`:

```rust
// теперь `sum` и `i` изменяемые!
let mut sum = 0;
let mut i = 1;

while i <= 5 {
    sum += i;
    i += 1;
}
```

Этот код успешно скомпилируется и отработает без ошибок.

## Дополнительные материалы

- [Документация по циклу `while`](https://doc.rust-lang.org/std/keyword.while.html)
