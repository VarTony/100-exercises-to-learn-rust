# Leaking data

The main concern around passing references to spawned threads is use-after-free bugs:
accessing data using a pointer to a memory region that's already been freed/de-allocated.\
If you're working with heap-allocated data, you can avoid the issue by
telling Rust that you'll never reclaim that memory: you choose to **leak memory**,
intentionally.

This can be done, for example, using the `Box::leak` method from Rust's standard library:

````rust
// Allocate a `u32` on the heap, by wrapping it in a `Box`.
let x = Box::new(41u32);
// Tell Rust that you'll never free that heap allocation
// using `Box::leak`. You can thus get back a 'static reference.
let static_ref: &'static mut u32 = Box::leak(x);
````
# Утечка данных (Leaking data)

Главная проблема при передаче ссылок в созданные потоки — это ошибки use-after-free:  
обращение к данным через указатель на область памяти, которая уже была освобождена.\
Если вы работаете с данными, выделенными в куче, можно избежать этой проблемы, указав Rust,  
что вы **никогда не освободите** эту память: вы намеренно выбираете **утечку памяти**.

Сделать это можно, например, с помощью метода `Box::leak` из стандартной библиотеки Rust:

```rust
// Выделяем `u32` в куче, обернув его в `Box`.
let x = Box::new(41u32);
// Сообщаем Rust, что эта память никогда не будет освобождена
// через `Box::leak`. Таким образом мы получаем ссылку с 'static временем жизни.
let static_ref: &'static mut u32 = Box::leak(x);
```

## Утечка данных ограничена процессом

Утечка данных опасна: если продолжать утекать память, рано или поздно
она закончится, и процесс завершится с ошибкой out-of-memory.

```rust
// Если оставить это выполняться какое-то время,
// в итоге будет израсходована вся доступная память.
fn oom_trigger() {
    loop {
        let v: Vec<usize> = Vec::with_capacity(1024);
        v.leak();
    }
}
```

В то же время память, утекшая через метод `leak`, на самом деле не «забыта».\
Операционная система умеет сопоставлять каждую область памяти с процессом, который за неё отвечает.  
Когда процесс завершится, операционная система освободит эту память.

Исходя из этого, утечка памяти может быть допустимой, если:

- Объём утекшей памяти ограничен или заранее известен, или
- Процесс живёт недолго, и вы уверены, что не исчерпаете
  всю доступную память до его завершения

«Пусть ОС сама разберётся» — вполне допустимая стратегия управления памятью,  
если ваш сценарий это позволяет.
