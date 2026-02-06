# Blog Project

Полнофункциональная система блога на Rust, объединяющая HTTP и gRPC API, клиентскую библиотеку, CLI-инструмент и WASM-фронтенд.

## Архитектура

Проект организован как Cargo workspace из четырёх крейтов:

```
blog-project/
├── blog-server/   # HTTP + gRPC сервер (Axum, tonic, sqlx, PostgreSQL)
├── blog-client/   # Клиентская библиотека (reqwest + tonic)
├── blog-cli/      # CLI-утилита (clap)
└── blog-wasm/     # WASM-фронтенд (Dioxus)
```

### blog-server

Бэкенд с Clean Architecture (Domain → Application → Data / Infrastructure → Presentation):

- **HTTP API** — Axum 0.8, порт настраивается через `HTTP_PORT`
- **gRPC API** — tonic 0.14, порт настраивается через `GRPC_PORT`
- **БД** — PostgreSQL через sqlx 0.8 (async, compile-time checked queries)
- **Аутентификация** — JWT (jsonwebtoken) + Argon2 (хеширование паролей)
- **Логирование** — tracing + tracing-subscriber
- **CORS** — tower-http, origins настраиваются через `CORS_ORIGINS`
- **Graceful shutdown** — обработка SIGTERM/SIGINT

Оба сервера (HTTP и gRPC) запускаются параллельно через `tokio::select!` и используют одну и ту же бизнес-логику из application-слоя.

### blog-client

Клиентская библиотека с поддержкой двух транспортов:

- `Transport::Http(url)` — HTTP через reqwest
- `Transport::Grpc(url)` — gRPC через tonic

`BlogClient` предоставляет единый API: `register`, `login`, `create_post`, `get_post`, `update_post`, `delete_post`, `list_posts`. Выбор транспорта определяется при создании клиента; диспетчеризация реализована через макрос `dispatch!`.

### blog-cli

CLI-утилита, использующая `blog-client`. Поддерживает все операции блога через командную строку. Умеет работать как по HTTP, так и по gRPC (флаг `--grpc`). JWT-токен автоматически сохраняется в файл `.blog_token` после регистрации/логина.

### blog-wasm

SPA-фронтенд на Dioxus 0.7, компилируемый в WebAssembly. Взаимодействует с сервером по HTTP через gloo-net. JWT-токен хранится в localStorage. Поддерживает регистрацию, вход, просмотр, создание, редактирование и удаление постов. Редактирование и удаление доступны только автору поста.

## Требования

- **Rust** 1.85+ (edition 2024)
- **PostgreSQL** 14+
- **Trunk** (для сборки WASM-фронтенда): `cargo install trunk`
- **protoc** (Protocol Buffers compiler): для генерации gRPC-кода

## Настройка окружения

### 1. Переменные окружения

Создайте файл `.env` в корне проекта:

```env
# HTTP сервер
HTTP_HOST=0.0.0.0
HTTP_PORT=7001

# gRPC сервер
GRPC_HOST=0.0.0.0
GRPC_PORT=50051

# CORS
CORS_ORIGINS=http://localhost:8080
CORS_MAX_AGE=3600

# PostgreSQL
DB_HOST=localhost
DB_PORT=5432
DB_NAME=blog_db
DB_USER=postgres
DB_PASSWORD=postgres
DB_MAX_CONN=5
DB_MIN_CONN=1
DB_TIMEOUT=5

# JWT
JWT_SECRET=your-secret-key-at-least-32-characters-long
JWT_EXPIRATION_HOURS=24
```

> `.env` добавлен в `.gitignore` и не попадает в репозиторий.

### 2. База данных

PostgreSQL запускается через Docker Compose. Параметры подключения берутся из `.env`:

```bash
make up        # Запустить PostgreSQL в Docker
make logs      # Посмотреть логи
make down      # Остановить контейнер
make clean     # Остановить и удалить данные (volumes)
```

Миграции применяются автоматически при старте сервера.

## Сборка и запуск

### Сервер

```bash
cargo run -p blog-server
```

Сервер применяет миграции автоматически при старте. HTTP и gRPC запускаются параллельно.

### CLI

```bash
cargo run -p blog-cli -- --help
```

Для подключения по gRPC вместо HTTP:

```bash
cargo run -p blog-cli -- --grpc <команда>
```

### WASM-фронтенд

```bash
cd blog-wasm
trunk serve
```

Фронтенд будет доступен по адресу `http://localhost:8080`.

## HTTP API

### Публичные эндпоинты

| Метод | Путь | Описание |
|-------|------|----------|
| GET | `/health` | Health check |
| POST | `/api/auth/register` | Регистрация пользователя |
| POST | `/api/auth/login` | Аутентификация |
| GET | `/api/posts` | Список постов (с пагинацией) |
| GET | `/api/posts/{id}` | Получение поста по ID |

### Защищённые эндпоинты (Bearer token)

| Метод | Путь | Описание |
|-------|------|----------|
| POST | `/api/posts` | Создание поста |
| PUT | `/api/posts/{id}` | Обновление поста (только автор) |
| DELETE | `/api/posts/{id}` | Удаление поста (только автор) |

## Примеры использования

### curl

**Регистрация:**

```bash
curl -X POST http://localhost:7001/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username": "ivan", "email": "ivan@example.com", "password": "Secret123!"}'
```

**Логин:**

```bash
curl -X POST http://localhost:7001/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "ivan", "password": "Secret123!"}'
```

Ответ содержит JWT-токен:

```json
{
  "token": "eyJhbGciOiJIUzI1NiJ9...",
  "user": {"id": 1, "username": "ivan", "email": "ivan@example.com", "created_at": "..."}
}
```

**Создание поста (с токеном):**

```bash
curl -X POST http://localhost:7001/api/posts \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <token>" \
  -d '{"title": "Мой первый пост", "content": "Содержание поста"}'
```

**Список постов:**

```bash
curl "http://localhost:7001/api/posts?limit=10&offset=0"
```

**Обновление поста:**

```bash
curl -X PUT http://localhost:7001/api/posts/1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <token>" \
  -d '{"title": "Обновлённый заголовок"}'
```

**Удаление поста:**

```bash
curl -X DELETE http://localhost:7001/api/posts/1 \
  -H "Authorization: Bearer <token>"
```

### CLI

```bash
# Регистрация
cargo run -p blog-cli -- register --username ivan --email ivan@example.com --password "Secret123!"

# Логин
cargo run -p blog-cli -- login --username ivan --password "Secret123!"

# Создание поста
cargo run -p blog-cli -- create-post --title "Мой пост" --content "Содержание"

# Создание поста через gRPC
cargo run -p blog-cli -- --grpc create-post --title "Мой пост" --content "Содержание"

# Получение поста
cargo run -p blog-cli -- get-post --id 1

# Обновление поста
cargo run -p blog-cli -- update-post --id 1 --title "Новый заголовок"

# Удаление поста
cargo run -p blog-cli -- delete-post --id 1

# Список постов
cargo run -p blog-cli -- list-posts
```

### WASM-фронтенд

1. Запустите сервер: `cargo run -p blog-server`
2. Запустите фронтенд: `cd blog-wasm && trunk serve`
3. Откройте `http://localhost:8080` в браузере
4. Зарегистрируйтесь или войдите в систему
5. Создавайте, редактируйте и удаляйте посты

## gRPC API

Сервис `BlogService` определён в `proto/blog.proto`:

| Метод | Описание |
|-------|----------|
| `RegisterUser` | Регистрация пользователя |
| `LoginUser` | Аутентификация |
| `CreatePost` | Создание поста (требует токен в metadata) |
| `GetPost` | Получение поста |
| `UpdatePost` | Обновление поста (требует токен) |
| `DeletePost` | Удаление поста (требует токен) |
| `ListPosts` | Список постов с пагинацией |

Для защищённых методов JWT-токен передаётся в gRPC metadata с ключом `authorization` в формате `Bearer <token>`.

## Технологии

| Компонент | Технологии |
|-----------|-----------|
| HTTP-сервер | Axum 0.8, tower-http |
| gRPC | tonic 0.14, prost |
| База данных | PostgreSQL, sqlx 0.8 |
| Аутентификация | jsonwebtoken, argon2 |
| CLI | clap 4 |
| WASM-фронтенд | Dioxus 0.7, gloo-net, gloo-storage |
| Сериализация | serde, prost (protobuf) |
| Логирование | tracing, tracing-subscriber |
| Async runtime | tokio |
