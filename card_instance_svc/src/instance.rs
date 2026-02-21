use card::Card;
use common::{Entity, EntityId};
use user::User;

pub struct CardInstance {
    id: EntityId,
    card: Card,
    owner: User,
}

impl CardInstance {
    pub fn new(card: Card, owner: User) -> Self {
        CardInstance { id: 0, card, owner }
    }

    pub fn with_id(id: EntityId, card: Card, owner: User) -> Self {
        CardInstance { id, card, owner }
    }

    pub fn card(&self) -> &Card {
        &self.card
    }

    pub fn owner(&self) -> &User {
        &self.owner
    }

    pub fn card_id(&self) -> EntityId {
        self.card.id()
    }
}

impl Entity for CardInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
