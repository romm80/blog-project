CREATE TABLE IF NOT EXISTS users
(
    id            BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    username      TEXT        NOT NULL,
    email         TEXT        NOT NULL,
    password_hash TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
    );

CREATE UNIQUE INDEX IF NOT EXISTS users_idx ON users (username);
CREATE UNIQUE INDEX IF NOT EXISTS email_idx ON users (email);