use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type UserId = i64;
pub type TradeId = i64;
pub type CardInstanceId = i64;

/// Status of a trade offer
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
pub enum TradeStatus {
    /// Initial offer made by initiator, awaiting recipient response
    Pending,
    /// Recipient requested changes, awaiting initiator response
    CounterOffered,
    /// Both parties have approved the trade
    Approved,
    /// Trade was rejected by one party
    Rejected,
    /// Trade was completed and items transferred
    Completed,
    /// Trade was cancelled before completion
    Cancelled,
}

impl std::fmt::Display for TradeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TradeStatus::Pending => write!(f, "pending"),
            TradeStatus::CounterOffered => write!(f, "counteroffered"),
            TradeStatus::Approved => write!(f, "approved"),
            TradeStatus::Rejected => write!(f, "rejected"),
            TradeStatus::Completed => write!(f, "completed"),
            TradeStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

/// Represents a trade offer between two users
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Trade {
    pub id: TradeId,
    pub initiator_id: UserId,
    pub recipient_id: UserId,
    pub status: TradeStatus,
    /// Cards offered by the initiator
    pub initiator_cards: Vec<CardInstanceId>,
    /// Cards offered by the recipient
    pub recipient_cards: Vec<CardInstanceId>,
    /// Has the initiator approved the current state?
    pub initiator_approved: bool,
    /// Has the recipient approved the current state?
    pub recipient_approved: bool,
    /// Who made the last modification?
    pub last_modified_by: UserId,
    /// Optional message from the last modifier
    pub message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Trade {
    /// Create a new trade offer from initiator to recipient
    pub fn new(
        initiator_id: UserId,
        recipient_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> Result<Self, String> {
        if initiator_id == recipient_id {
            return Err("Cannot trade with yourself".to_string());
        }

        if initiator_cards.is_empty() && recipient_cards.is_empty() {
            return Err("Trade must include at least one card from either party".to_string());
        }

        let now = Utc::now();

        Ok(Self {
            id: 0,
            initiator_id,
            recipient_id,
            status: TradeStatus::Pending,
            initiator_cards,
            recipient_cards,
            initiator_approved: true, // Initiator auto-approves their own offer
            recipient_approved: false,
            last_modified_by: initiator_id,
            message,
            created_at: now,
            updated_at: now,
        })
    }

    /// Check if trade can be modified
    pub fn can_be_modified(&self) -> bool {
        matches!(
            self.status,
            TradeStatus::Pending | TradeStatus::CounterOffered
        )
    }

    /// Check if trade can be approved by a user
    pub fn can_approve(&self, user_id: UserId) -> Result<(), String> {
        if !self.can_be_modified() {
            return Err(format!("Trade is in {} state and cannot be approved", self.status));
        }

        if user_id != self.initiator_id && user_id != self.recipient_id {
            return Err("User is not part of this trade".to_string());
        }

        Ok(())
    }

    /// Check if both parties have approved
    pub fn is_fully_approved(&self) -> bool {
        self.initiator_approved && self.recipient_approved
    }

    /// User approves the current trade state
    pub fn approve(&mut self, user_id: UserId) -> Result<(), String> {
        self.can_approve(user_id)?;

        if user_id == self.initiator_id {
            self.initiator_approved = true;
        } else {
            self.recipient_approved = true;
        }

        // If both approved, mark as ready
        if self.is_fully_approved() {
            self.status = TradeStatus::Approved;
        }

        self.updated_at = Utc::now();
        Ok(())
    }

    /// User proposes a counter-offer (modifies the trade)
    pub fn counter_offer(
        &mut self,
        user_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> Result<(), String> {
        if !self.can_be_modified() {
            return Err(format!("Trade is in {} state and cannot be modified", self.status));
        }

        if user_id != self.initiator_id && user_id != self.recipient_id {
            return Err("User is not part of this trade".to_string());
        }

        if initiator_cards.is_empty() && recipient_cards.is_empty() {
            return Err("Trade must include at least one card from either party".to_string());
        }

        // Update the trade
        self.initiator_cards = initiator_cards;
        self.recipient_cards = recipient_cards;
        self.message = message;
        self.last_modified_by = user_id;
        self.status = TradeStatus::CounterOffered;

        // Reset approvals, except for the user making the change
        if user_id == self.initiator_id {
            self.initiator_approved = true;
            self.recipient_approved = false;
        } else {
            self.initiator_approved = false;
            self.recipient_approved = true;
        }

        self.updated_at = Utc::now();
        Ok(())
    }

    /// Reject the trade
    pub fn reject(&mut self, user_id: UserId) -> Result<(), String> {
        if !self.can_be_modified() {
            return Err(format!("Trade is in {} state and cannot be rejected", self.status));
        }

        if user_id != self.initiator_id && user_id != self.recipient_id {
            return Err("User is not part of this trade".to_string());
        }

        self.status = TradeStatus::Rejected;
        self.last_modified_by = user_id;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Cancel the trade (only by initiator before approval)
    pub fn cancel(&mut self, user_id: UserId) -> Result<(), String> {
        if user_id != self.initiator_id {
            return Err("Only the initiator can cancel a trade".to_string());
        }

        if !self.can_be_modified() {
            return Err(format!("Trade is in {} state and cannot be cancelled", self.status));
        }

        self.status = TradeStatus::Cancelled;
        self.last_modified_by = user_id;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Mark trade as completed after items are transferred
    pub fn complete(&mut self) -> Result<(), String> {
        if self.status != TradeStatus::Approved {
            return Err("Trade must be approved by both parties before completion".to_string());
        }

        self.status = TradeStatus::Completed;
        self.updated_at = Utc::now();
        Ok(())
    }
}

/// Summary view of a trade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeSummary {
    pub id: TradeId,
    pub initiator_id: UserId,
    pub recipient_id: UserId,
    pub status: TradeStatus,
    pub initiator_card_count: usize,
    pub recipient_card_count: usize,
    pub initiator_approved: bool,
    pub recipient_approved: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Trade> for TradeSummary {
    fn from(trade: Trade) -> Self {
        Self {
            id: trade.id,
            initiator_id: trade.initiator_id,
            recipient_id: trade.recipient_id,
            status: trade.status,
            initiator_card_count: trade.initiator_cards.len(),
            recipient_card_count: trade.recipient_cards.len(),
            initiator_approved: trade.initiator_approved,
            recipient_approved: trade.recipient_approved,
            created_at: trade.created_at,
            updated_at: trade.updated_at,
        }
    }
}
