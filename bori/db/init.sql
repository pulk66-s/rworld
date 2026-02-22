CREATE TABLE
    IF NOT EXISTS users (
        id BIGSERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT NOT NULL UNIQUE,
        hashed_password TEXT NOT NULL
    );

CREATE TABLE
    IF NOT EXISTS cards (id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL);

CREATE TABLE
    IF NOT EXISTS card_instances (
        id BIGSERIAL PRIMARY KEY,
        card_id BIGINT NOT NULL,
        owner_id BIGINT NOT NULL,
        CONSTRAINT fk_card_instances_card FOREIGN KEY (card_id) REFERENCES cards (id) ON DELETE RESTRICT,
        CONSTRAINT fk_card_instances_owner FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE
    );

CREATE TABLE
    IF NOT EXISTS card_inventories (
        inventory_id BIGINT NOT NULL,
        item_id BIGINT NOT NULL,
        quantity INTEGER NOT NULL CHECK (quantity >= 0),
        CONSTRAINT fk_card_inventories_item FOREIGN KEY (item_id) REFERENCES card_instances (id) ON DELETE CASCADE,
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