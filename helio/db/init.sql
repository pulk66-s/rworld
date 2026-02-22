CREATE TABLE
    IF NOT EXISTS users (
        id BIGSERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT NOT NULL UNIQUE,
        hashed_password TEXT NOT NULL
    );

CREATE TABLE
    IF NOT EXISTS items (id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL);

CREATE TABLE
    IF NOT EXISTS item_instances (
        id BIGSERIAL PRIMARY KEY,
        item_id BIGINT NOT NULL,
        owner_id BIGINT NOT NULL,
        CONSTRAINT fk_item_instances_item FOREIGN KEY (item_id) REFERENCES items (id) ON DELETE RESTRICT,
        CONSTRAINT fk_item_instances_owner FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE
    );

CREATE TABLE
    IF NOT EXISTS item_inventories (
        inventory_id BIGINT NOT NULL,
        item_id BIGINT NOT NULL,
        quantity INTEGER NOT NULL CHECK (quantity >= 0),
        CONSTRAINT fk_item_inventories_item FOREIGN KEY (item_id) REFERENCES item_instances (id) ON DELETE CASCADE,
        PRIMARY KEY (inventory_id, item_id)
    );

CREATE TABLE
    IF NOT EXISTS permissions (
        user_id BIGINT NOT NULL,
        service TEXT NOT NULL,
        action TEXT NOT NULL,
        CONSTRAINT fk_permissions_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
        CONSTRAINT uq_permissions_user_service_action UNIQUE (user_id, service, action)
    );
