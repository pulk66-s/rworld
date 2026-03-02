-- Frame System Database Schema

-- Table for storing frame definitions
CREATE TABLE IF NOT EXISTS frames (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    media_url TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Table for storing frame instances (owned by users)
CREATE TABLE IF NOT EXISTS frame_instances (
    id BIGSERIAL PRIMARY KEY,
    frame_id BIGINT NOT NULL,
    owner_id BIGINT NOT NULL,
    CONSTRAINT fk_frame_instances_frame FOREIGN KEY (frame_id) REFERENCES frames (id) ON DELETE RESTRICT,
    CONSTRAINT fk_frame_instances_owner FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE
);

-- Table for storing frame inventory (tracks quantity per user)
CREATE TABLE IF NOT EXISTS frame_inventories (
    inventory_id BIGINT NOT NULL,
    frame_id BIGINT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity >= 0),
    CONSTRAINT fk_frame_inventories_frame FOREIGN KEY (frame_id) REFERENCES frame_instances (id) ON DELETE CASCADE,
    PRIMARY KEY (inventory_id, frame_id)
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_frames_name ON frames(name);
CREATE INDEX IF NOT EXISTS idx_frame_instances_frame_id ON frame_instances(frame_id);
CREATE INDEX IF NOT EXISTS idx_frame_instances_owner_id ON frame_instances(owner_id);
CREATE INDEX IF NOT EXISTS idx_frame_inventories_inventory_id ON frame_inventories(inventory_id);
