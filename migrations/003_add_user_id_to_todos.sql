-- Add user_id column to todos table for multi-tenant architecture
-- This enforces strict ownership at the database level

ALTER TABLE todos
ADD COLUMN user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE;

-- Create index for efficient user-scoped queries
CREATE INDEX idx_todos_user_id ON todos(user_id);

-- Update existing todos to assign them to the first user (migration only)
-- In production, you'd need a proper data migration strategy
UPDATE todos
SET user_id = (SELECT id FROM users LIMIT 1)
WHERE user_id IS NULL;
