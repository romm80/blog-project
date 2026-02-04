CREATE TABLE IF NOT EXISTS posts
(
    id         BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    title      TEXT        NOT NULL,
    content    TEXT        NOT NULL,
    author_id  BIGINT REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS author_id_idx ON posts (author_id);
CREATE INDEX IF NOT EXISTS created_at_idx ON posts (created_at);