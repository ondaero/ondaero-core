# Ondaero Core

Общий код **Ondaero для Windows** ([ondaero-windows](https://github.com/ondaero/ondaero-windows)) и
**Ondaero для Linux** ([ondaero-linux](https://github.com/ondaero/ondaero-linux)). Часть экосистемы
[Ondaero](https://github.com/ondaero/ondaero).

| Крейт | Что в нём |
|---|---|
| `ondaero-core` | Таймер фокуса, задачи и напоминания, календарь, полка, буфер обмена, заряд, тексты песен, хуки ИИ-агентов, выпуски обновлений — и общие ресурсы: иконки, фигурки ассистента, палитра (`assets/`) |
| `ondaero-assistant` | Правила ассистента, общие для всех систем: что отвечают ИИ, как их читать, их ошибки словами острова |

Продукты подключают ядро как git-зависимость:

```toml
ondaero-core = { git = "https://github.com/ondaero/ondaero-core" }
ondaero-assistant = { git = "https://github.com/ondaero/ondaero-core" }
```

Отдельных выпусков у ядра нет: каждый продукт собирается с тем коммитом, который записан в его `Cargo.lock`. Нужен
Rust 1.88 или новее. Отдельно ядро ставить не нужно.

После правки здесь — `cargo update -p ondaero-core -p ondaero-assistant` в продукте.

Проверки: `cargo test --release`.

## Происхождение и лицензия

Основано на **[Isle](https://github.com/zickrian/isle)** © zickrian и участники проекта (GPL-3.0-or-later) и
изменено для Ondaero. Распространяется на тех же условиях — [GPL-3.0-or-later](LICENSE). Ondaero — независимый
проект и не связан с авторами Isle.
