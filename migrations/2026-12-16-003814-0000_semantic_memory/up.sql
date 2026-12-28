-- Your SQL goes here
CREATE TABLE semantic_memory (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  content TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TRIGGER trg_semantic_memory_updated_at
BEFORE UPDATE ON semantic_memory
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();
