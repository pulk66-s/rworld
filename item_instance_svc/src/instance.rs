use common::{Entity, EntityId};
use item::Item;
use user::User;

pub struct ItemInstance {
    id: EntityId,
    item: Item,
    owner: User,
}

impl ItemInstance {
    pub fn new(item: Item, owner: User) -> Self {
        Self { id: 0, item, owner }
    }

    pub fn with_id(id: EntityId, item: Item, owner: User) -> Self {
        Self { id, item, owner }
    }

    pub fn item(&self) -> &Item {
        &self.item
    }

    pub fn owner(&self) -> &User {
        &self.owner
    }

    pub fn item_id(&self) -> EntityId {
        self.item.id()
    }
}

impl Entity for ItemInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
