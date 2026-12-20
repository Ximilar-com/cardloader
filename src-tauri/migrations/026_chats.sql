-- The Chat page: conversations with an LLM service about what Cardloader keeps. `setup` is what every request of a
-- conversation begins with (the instructions and the tools, as JSON), kept as it was when the conversation began: a
-- service caches an unchanged beginning, and Claude's newer models refuse a history whose beginning changed.
CREATE TABLE chats (
    id            TEXT PRIMARY KEY,
    title         TEXT NOT NULL,
    service       TEXT NOT NULL,
    model         TEXT NOT NULL,
    setup         TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    input_tokens  INTEGER NOT NULL DEFAULT 0,
    output_tokens INTEGER NOT NULL DEFAULT 0
);

-- What was said, in order. `kind` is 'user' (the user's message), 'model' (a reply as the service gave it, with the
-- tools it asks for), 'results' (what those tools answered) or 'note' (the app's own: stopped, an error); `body` is
-- its JSON.
CREATE TABLE chat_messages (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    chat_id    TEXT NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
    kind       TEXT NOT NULL,
    body       TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX chat_messages_by_chat ON chat_messages(chat_id, id);
