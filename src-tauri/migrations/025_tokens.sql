-- Tokens an LLM service (OpenAI, Claude, OpenRouter) read and wrote for a card, every analysis and every answer added
-- up, also answers that couldn't be used: the service bills them all.
ALTER TABLE items ADD COLUMN input_tokens INTEGER NOT NULL DEFAULT 0;
ALTER TABLE items ADD COLUMN output_tokens INTEGER NOT NULL DEFAULT 0;
