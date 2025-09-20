# Learn Rust, one exercise at a time

You've heard about Rust, but you never had the chance to try it out?\
This course is for you!

You'll learn Rust by solving 100 exercises.\
You'll go from knowing nothing about Rust to being able to start
writing your own programs, one exercise at a time.

> [!NOTE]
> This course has been written by [Mainmatter](https://mainmatter.com/rust-consulting/).\
> It's one of the trainings in [our portfolio of Rust workshops](https://mainmatter.com/services/workshops/rust/).\
> Check out our [landing page](https://mainmatter.com/rust-consulting/) if you're looking for Rust consulting or
> training!

## Getting started

Go to [rust-exercises.com](https://rust-exercises.com) and follow the instructions there
to get started with the course.

## Requirements

- **Rust** (follow instructions [here](https://www.rust-lang.org/tools/install)).\
  If `rustup` is already installed on your system, run `rustup update` (or another appropriate command depending on how
  you installed Rust on your system)
  to make sure you're running on the latest stable version.
- _(Optional but recommended)_ An IDE with Rust autocompletion support.
  We recommend one of the following:
  - [RustRover](https://www.jetbrains.com/rust/);
  - [Visual Studio Code](https://code.visualstudio.com) with
    the [`rust-analyzer`](https://marketplace.visualstudio.com/items?itemName=matklad.rust-analyzer) extension.

## Solutions

You can find the solutions to the exercises in
the [`solutions` branch](https://github.com/mainmatter/100-exercises-to-learn-rust/tree/solutions) of this repository.

# License

Copyright © 2024- Mainmatter GmbH (https://mainmatter.com), released under the
[Creative Commons Attribution-NonCommercial 4.0 International license](https://creativecommons.org/licenses/by-nc/4.0/).


# 100 упражнений для изучения Rust

## Добро пожаловать

Добро пожаловать в «100 упражнений для изучения Rust»!

В этом курсе вы будете изучать основные концепции Rust, выполняя по одному упражнению за раз.  
Вы узнаете о синтаксисе Rust, его системе типов, стандартной библиотеке и экосистеме.

Мы не предполагаем, что вы уже знакомы с Rust, но считаем, что вы знаете хотя бы ещё один язык программирования.  
Мы также не предполагаем, что вы уже знакомы с системным программированием или управлением памятью. Эти темы будут рассмотрены в рамках курса.

**Иными словами, мы начнём с нуля!**  
Вы будете накапливать знания о Rust небольшими, посильными шагами. К концу курса вы решите около 100 упражнений, что позволит вам уверенно работать над небольшими и средними проектами на Rust.

---

## Методология

Этот курс основан на принципе **«учись, делая»**.  
Он разработан как интерактивный и практический.

Mainmatter разработала этот курс для проведения в аудитории в течение 4 дней:  
каждый участник проходит уроки в своём темпе, а опытный преподаватель направляет его, отвечает на вопросы и при необходимости углубляется в темы.

📌 Вы можете записаться на следующее занятие с преподавателем на нашем сайте.  
Если вы хотите организовать индивидуальное занятие для своей компании, пожалуйста, свяжитесь с нами.

Вы также можете проходить курс самостоятельно, но мы рекомендуем найти друга или наставника, который поможет вам, если вы застрянете.  
Решения для всех упражнений можно найти в ветке **solutions** репозитория GitHub.

---

## Форматы

Материалы курса доступны:
- 📖 В браузере,
- 📄 В формате PDF (для чтения офлайн),
- 📚 В виде печатной книги в мягкой обложке (Amazon).

---

## Структура курса

Слева в интерфейсе вы видите разделы. Каждый раздел посвящён новой концепции или функции языка Rust.  
К каждому разделу прилагается упражнение для закрепления материала.

Упражнения можно найти в дополнительном репозитории GitHub.  
Склонируйте репозиторий перед началом работы:

```bash
# Если у вас настроен SSH-ключ с GitHub
git clone git@github.com:mainmatter/100-exercises-to-learn-rust.git

# Иначе используйте HTTPS:
git clone https://github.com/mainmatter/100-exercises-to-learn-rust.git
```
## Работа с упражнениями

Мы рекомендуем работать в отдельной ветке, чтобы удобно отслеживать прогресс и при необходимости получать обновления:

```bash
cd 100-exercises-to-learn-rust  
git checkout -b my-solutions
```

Все упражнения находятся в папке **exercises**.  
Каждое упражнение — это пакет на Rust:
- 📂 `src/lib.rs` содержит условие
- 🧩 набор тестов автоматически проверяет решение

---

## Инструменты

Чтобы пройти курс, вам понадобится:

🦀 **Rust**  
Если уже установлен, запустите:

```bash
rustup update
```

чтобы убедиться, что у вас последняя стабильная версия.

💻 **Среда разработки (рекомендуется):**
- RustRover
- VS Code с расширением rust-analyzer

⚙️ **wr (Workshop Runner)**  
CLI-инструмент для проверки решений.  
Установите `wr` по инструкции на его сайте.

После установки запустите курс:

```bash
wr
```

Команда проверит решение текущего упражнения.  
Не переходите к следующему разделу, пока не решите текущее упражнение.

Мы рекомендуем сохранять решения в Git, чтобы отслеживать прогресс и при необходимости «откатиться» к определённому моменту.

---

## Автор

Курс написал **Лука Пальмиери** (главный технический консультант в Mainmatter).
- Работает с Rust с 2018 года (TrueLayer → AWS).
- Автор книги *«От нуля до продакшена на Rust»*.
- Автор и мейнтейнер проектов с открытым исходным кодом: **cargo-chef**, **Pavex**, **wiremock**.

---

## Упражнение

Упражнение для этого раздела:  
📂 `01_intro/00_welcome`
