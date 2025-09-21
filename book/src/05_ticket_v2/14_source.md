# `Error::source`

Есть ещё одна деталь, которую нужно обсудить, чтобы завершить обзор трейта `Error`: метод `source`.

```rust
// На этот раз полное определение!
pub trait Error: Debug + Display {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}
```

Метод `source` позволяет получить доступ к **причине ошибки**, если она есть.  
Ошибки часто образуют цепочки: одна ошибка является причиной другой.  
Например, высокоуровневая ошибка (не удалось подключиться к базе данных) может быть вызвана низкоуровневой (не удалось разрешить имя хоста базы).  
Метод `source` позволяет «пройтись» по всей цепочке ошибок, что часто полезно при логировании и отладке.

---

## Реализация `source`

Трейт `Error` предоставляет реализацию метода `source` по умолчанию, которая всегда возвращает `None` (т.е. нет причины).  
Именно поэтому вам не нужно было думать о `source` в предыдущих примерах.  
Вы можете переопределить это поведение и указать причину для своего типа ошибки.

```rust
use std::error::Error;

#[derive(Debug)]
struct DatabaseError {
    source: std::io::Error
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Failed to connect to the database")
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}
```

В этом примере `DatabaseError` оборачивает `std::io::Error` как источник.  
Мы переопределяем метод `source`, чтобы вернуть этот источник при вызове.

---

## `&(dyn Error + 'static)`

Что означает тип `&(dyn Error + 'static)`? Давайте разберём:

- `dyn Error` — это **объект трейта**. Он позволяет ссылаться на любой тип, реализующий трейт `Error`.
- `'static` — специальный **параметр времени жизни**.  
  `'static` означает, что ссылка действительна «сколько нужно», то есть на протяжении всей программы.

Вместе: `&(dyn Error + 'static)` — это ссылка на объект трейта `Error`, действительная на всём протяжении работы программы.

Не стоит сейчас слишком переживать о деталях — эти концепции будут разбираться позже.

---

## Реализация `source` с помощью `thiserror`

`thiserror` предоставляет три способа автоматически реализовать `source` для ваших типов ошибок:

- Поле с именем `source` будет автоматически использовано как причина ошибки.
  ```rust
  use thiserror::Error;

  #[derive(Error, Debug)]
  pub enum MyError {
    #[error("Failed to connect to the database")]
    DatabaseError {
        source: std::io::Error
    }
  }
  ```

- Поле с атрибутом `#[source]` также будет использовано как причина ошибки.
  ```rust
  use thiserror::Error;

  #[derive(Error, Debug)]
  pub enum MyError {
    #[error("Failed to connect to the database")]
    DatabaseError {
        #[source]
        inner: std::io::Error
     }
  }
  ```

- Поле с атрибутом `#[from]` будет использовано как причина ошибки **и**  
  `thiserror` автоматически сгенерирует реализацию `From` для преобразования указанного типа в ваш тип ошибки.
  ```rust
  use thiserror::Error;

  #[derive(Error, Debug)]
  pub enum MyError {
    #[error("Failed to connect to the database")]
    DatabaseError {
        #[from]
        inner: std::io::Error
    }
  }
  ```

---

## Оператор `?`

Оператор `?` — это сокращение для проброса ошибок.  
Когда он используется в функции, возвращающей `Result`, выполнение завершается с ошибкой сразу, если `Result` содержит `Err`.

Пример:

```rust
use std::fs::File;

fn read_file() -> Result<String, std::io::Error> {
    let mut file = File::open("file.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
```

Эквивалентно:

```rust
use std::fs::File;

fn read_file() -> Result<String, std::io::Error> {
    let mut file = match File::open("file.txt") {
        Ok(file) => file,
        Err(e) => {
            return Err(e);
        }
    };
    let mut contents = String::new();
    match file.read_to_string(&mut contents) {
        Ok(_) => (),
        Err(e) => {
        return Err(e);
        }
    }
    Ok(contents)
    }
```

Использование оператора `?` позволяет значительно сократить код обработки ошибок.  
В частности, `?` автоматически преобразует тип ошибки операции в тип ошибки функции, если существует подходящая реализация `From`.
