use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type UserId = i64;
pub type AuctionId = i64;
pub type BidId = i64;
pub type CardInstanceId = i64;
pub type Price = i64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
pub enum AuctionStatus {
    Active,
    Completed,
    Cancelled,
    Expired,
}

impl std::fmt::Display for AuctionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuctionStatus::Active => write!(f, "active"),
            AuctionStatus::Completed => write!(f, "completed"),
            AuctionStatus::Cancelled => write!(f, "cancelled"),
            AuctionStatus::Expired => write!(f, "expired"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Auction {
    pub id: AuctionId,
    pub card_instance_id: CardInstanceId,
    pub seller_id: UserId,
    pub starting_price: Price,
    pub current_price: Price,
    pub buyout_price: Option<Price>,
    pub min_bid_increment: Price,
    pub status: AuctionStatus,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub winner_id: Option<UserId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Auction {
    pub fn new(
        card_instance_id: CardInstanceId,
        seller_id: UserId,
        starting_price: Price,
        buyout_price: Option<Price>,
        duration_hours: i64,
    ) -> Result<Self, String> {
        if starting_price <= 0 {
            return Err("Starting price must be positive".to_string());
        }

        if let Some(buyout) = buyout_price {
            if buyout <= starting_price {
                return Err("Buyout price must be greater than starting price".to_string());
            }
        }

        let start_time = Utc::now();
        let end_time = start_time + chrono::Duration::hours(duration_hours);

        Ok(Self {
            id: 0,
            card_instance_id,
            seller_id,
            starting_price,
            current_price: starting_price,
            buyout_price,
            min_bid_increment: (starting_price as f64 * 0.05).max(100.0) as Price, // 5% or min 100
            status: AuctionStatus::Active,
            start_time,
            end_time,
            winner_id: None,
            created_at: start_time,
            updated_at: start_time,
        })
    }

    pub fn is_active(&self) -> bool {
        self.status == AuctionStatus::Active && Utc::now() < self.end_time
    }

    pub fn has_expired(&self) -> bool {
        self.status == AuctionStatus::Active && Utc::now() >= self.end_time
    }

    pub fn can_place_bid(&self, amount: Price) -> Result<(), String> {
        if !self.is_active() {
            return Err("Auction is not active".to_string());
        }

        if amount < self.current_price + self.min_bid_increment {
            return Err(format!(
                "Bid must be at least {} (current price {} + min increment {})",
                self.current_price + self.min_bid_increment,
                self.current_price,
                self.min_bid_increment
            ));
        }

        Ok(())
    }

    pub fn is_buyout(&self, amount: Price) -> bool {
        if let Some(buyout) = self.buyout_price {
            amount >= buyout
        } else {
            false
        }
    }

    pub fn place_bid(&mut self, bidder_id: UserId, amount: Price) -> Result<bool, String> {
        if self.seller_id == bidder_id {
            return Err("Seller cannot bid on their own auction".to_string());
        }

        self.can_place_bid(amount)?;

        let is_buyout = self.is_buyout(amount);
        
        self.current_price = amount;
        self.winner_id = Some(bidder_id);
        
        if is_buyout {
            self.status = AuctionStatus::Completed;
        }

        Ok(is_buyout)
    }

    pub fn cancel(&mut self, user_id: UserId) -> Result<(), String> {
        if self.seller_id != user_id {
            return Err("Only seller can cancel auction".to_string());
        }

        if self.status != AuctionStatus::Active {
            return Err("Can only cancel active auctions".to_string());
        }

        if self.current_price > self.starting_price {
            return Err("Cannot cancel auction with active bids".to_string());
        }

        self.status = AuctionStatus::Cancelled;
        Ok(())
    }

    pub fn complete(&mut self) -> Result<(), String> {
        if self.status != AuctionStatus::Active {
            return Err("Auction is not active".to_string());
        }

        if !self.has_expired() {
            return Err("Auction has not ended yet".to_string());
        }

        if self.winner_id.is_some() {
            self.status = AuctionStatus::Completed;
        } else {
            self.status = AuctionStatus::Expired;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Bid {
    pub id: BidId,
    pub auction_id: AuctionId,
    pub bidder_id: UserId,
    pub amount: Price,
    pub bid_time: DateTime<Utc>,
    pub is_winner: bool,
    pub created_at: DateTime<Utc>,
}

impl Bid {
    pub fn new(auction_id: AuctionId, bidder_id: UserId, amount: Price) -> Self {
        Self {
            id: 0,
            auction_id,
            bidder_id,
            amount,
            bid_time: Utc::now(),
            is_winner: false,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuctionWithBids {
    pub auction: Auction,
    pub bids: Vec<Bid>,
    pub bid_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuctionSummary {
    pub id: AuctionId,
    pub card_instance_id: CardInstanceId,
    pub seller_id: UserId,
    pub current_price: Price,
    pub buyout_price: Option<Price>,
    pub status: AuctionStatus,
    pub end_time: DateTime<Utc>,
    pub bid_count: i64,
}
