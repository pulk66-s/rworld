use card::{Card, CardCondition};
use common::{Entity, EntityId};
use user::User;

pub struct CardInstance {
    id: EntityId,
    card: Card,
    owner: User,
    condition: CardCondition,
}

impl CardInstance {
    pub fn new(card: Card, owner: User) -> Self {
        CardInstance { 
            id: 0, 
            card, 
            owner,
            condition: CardCondition::NearMint, // Default condition for new instances
        }
    }

    pub fn with_id(id: EntityId, card: Card, owner: User, condition: CardCondition) -> Self {
        CardInstance { id, card, owner, condition }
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

    pub fn condition(&self) -> CardCondition {
        self.condition
    }

    pub fn condition_str(&self) -> &'static str {
        self.condition.as_str()
    }

    pub fn set_condition(&mut self, condition: CardCondition) {
        self.condition = condition;
    }
}

impl Entity for CardInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
