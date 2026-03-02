use common::{Entity, EntityId};
use frame::Frame;
use user::User;

pub struct FrameInstance {
    id: EntityId,
    frame: Frame,
    owner: User,
}

impl FrameInstance {
    pub fn new(frame: Frame, owner: User) -> Self {
        Self { id: 0, frame, owner }
    }

    pub fn with_id(id: EntityId, frame: Frame, owner: User) -> Self {
        Self { id, frame, owner }
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    pub fn owner(&self) -> &User {
        &self.owner
    }

    pub fn frame_id(&self) -> EntityId {
        self.frame.id()
    }
}

impl Entity for FrameInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
