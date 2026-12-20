# IsoArch · Асинхронный сервис (Rust)

Доп. ЛР «Межсервисное взаимодействие». Сервис выполняет отложенное действие в системе IsoArch:
меняет положение 3D-модели услуги (изотопной сигнатуры). Основной сервис — FastAPI
[isoarch-service-backend](../isoarch-service-backend), ветка `async-service-threejs`.

Rust 2024 · actix-web · tokio · reqwest · serde · dotenv · rand.

## Как работает

1. Основной сервис при `GET /services/feed/{id}?next=true` отправляет текущие углы модели:
   `POST /rotate` с телом `{"id": 2, "rotation_x": 209.0, "rotation_y": 323.5}`.
2. Сервис сразу отвечает `202 Accepted` с `{"id": 2, "delay_seconds": 7, "message": "..."}`
   и запускает задачу `tokio::spawn` — обработчик не ждёт расчёта.
3. Задача ждёт 5–10 секунд (`tokio::time::sleep`) и вычисляет новые углы по предыдущим:

   ```
   x' = (x + 45 + 15·sin y) mod 360
   y' = (y + 30 + 15·cos x) mod 360
   ```

   Шаг по X — от 30° до 60°, по Y — от 15° до 45°; углы округляются до сотых.
4. Результат вносится в основной сервис по HTTP, без обращения к БД:
   `PUT {MAIN_SERVICE_URL}/services/{id}/rotation` с `{"token": "IsoArch8", "rotation_x": …, "rotation_y": …}`.
   Основной сервис сверяет `token` с константным ключом на 8 байт.

У сервиса один HTTP-метод — `POST /rotate`.

## Запуск

```bash
cp .env.example .env   # HOST, LISTEN_PORT, MAIN_SERVICE_URL, ASYNC_TOKEN
cargo run              # http://127.0.0.1:8001
cargo test             # формула, диапазон углов, задержка 5–10 с, отложенный расчёт
```

Проверка без основного сервиса не имеет смысла: результат отправляется в FastAPI.
Порядок показа — `docs/async_demo_steps.md` в репозитории бэкенда.

## Структура

```
├── Cargo.toml
├── .env.example
└── src
    ├── main.rs          # запуск сервера
    ├── server.rs        # настройки из .env, HttpServer, общий reqwest::Client
    ├── handlers.rs      # POST /rotate, tokio::spawn, PUT в основной сервис
    ├── calculation.rs   # задержка 5–10 с и формула нового положения + тесты
    └── models.rs        # RotateRequest, RotateAccepted, RotationResult
```
