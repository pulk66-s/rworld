use crate::{Auction, AuctionId, AuctionSummary, AuctionWithBids, Bid, BidId, CardInstanceId, UserId};
use sqlx::{PgPool, Row};
use std::future::Future;

pub trait AuctionStorage: Send + Sync {
    /// Create a new auction
    fn create_auction(&self, auction: Auction) -> impl Future<Output = Result<Auction, String>> + Send;

    /// Get auction by ID
    fn get_auction(&self, auction_id: AuctionId) -> impl Future<Output = Result<Option<Auction>, String>> + Send;

    /// Get auction with all its bids
    fn get_auction_with_bids(&self, auction_id: AuctionId) -> impl Future<Output = Result<Option<AuctionWithBids>, String>> + Send;

    /// Update auction
    fn update_auction(&self, auction: &Auction) -> impl Future<Output = Result<(), String>> + Send;

    /// Get all active auctions
    fn get_active_auctions(&self, limit: i64, offset: i64) -> impl Future<Output = Result<Vec<AuctionSummary>, String>> + Send;

    /// Get auctions by seller
    fn get_auctions_by_seller(&self, seller_id: UserId, limit: i64) -> impl Future<Output = Result<Vec<Auction>, String>> + Send;

    /// Get auctions a user has bid on
    fn get_auctions_by_bidder(&self, bidder_id: UserId, limit: i64) -> impl Future<Output = Result<Vec<AuctionWithBids>, String>> + Send;

    /// Get expired auctions that need to be closed
    fn get_expired_auctions(&self) -> impl Future<Output = Result<Vec<Auction>, String>> + Send;

    /// Create a new bid
    fn create_bid(&self, bid: Bid) -> impl Future<Output = Result<Bid, String>> + Send;

    /// Get all bids for an auction
    fn get_bids_for_auction(&self, auction_id: AuctionId) -> impl Future<Output = Result<Vec<Bid>, String>> + Send;

    /// Get bid count for an auction
    fn get_bid_count(&self, auction_id: AuctionId) -> impl Future<Output = Result<i64, String>> + Send;

    /// Mark winning bid
    fn mark_winning_bid(&self, bid_id: BidId) -> impl Future<Output = Result<(), String>> + Send;

    /// Check if card instance is already in an active auction
    fn is_card_in_active_auction(&self, card_instance_id: CardInstanceId) -> impl Future<Output = Result<bool, String>> + Send;
}

#[derive(Clone)]
pub struct PostgresAuctionStorage {
    pool: PgPool,
}

impl PostgresAuctionStorage {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl AuctionStorage for PostgresAuctionStorage {
    async fn create_auction(&self, auction: Auction) -> Result<Auction, String> {
        sqlx::query_as::<_, Auction>(
            "INSERT INTO auctions (card_instance_id, seller_id, starting_price, current_price, 
             buyout_price, min_bid_increment, status, start_time, end_time) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) 
             RETURNING *"
        )
        .bind(auction.card_instance_id)
        .bind(auction.seller_id)
        .bind(auction.starting_price)
        .bind(auction.current_price)
        .bind(auction.buyout_price)
        .bind(auction.min_bid_increment)
        .bind(&auction.status)
        .bind(auction.start_time)
        .bind(auction.end_time)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to create auction: {}", e))
    }

    async fn get_auction(&self, auction_id: AuctionId) -> Result<Option<Auction>, String> {
        sqlx::query_as::<_, Auction>("SELECT * FROM auctions WHERE id = $1")
            .bind(auction_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Failed to fetch auction: {}", e))
    }

    async fn get_auction_with_bids(&self, auction_id: AuctionId) -> Result<Option<AuctionWithBids>, String> {
        let auction = match self.get_auction(auction_id).await? {
            Some(a) => a,
            None => return Ok(None),
        };

        let bids = self.get_bids_for_auction(auction_id).await?;
        let bid_count = bids.len() as i64;

        Ok(Some(AuctionWithBids {
            auction,
            bids,
            bid_count,
        }))
    }

    async fn update_auction(&self, auction: &Auction) -> Result<(), String> {
        sqlx::query(
            "UPDATE auctions SET current_price = $1, status = $2, winner_id = $3, updated_at = NOW() 
             WHERE id = $4"
        )
        .bind(auction.current_price)
        .bind(&auction.status)
        .bind(auction.winner_id)
        .bind(auction.id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update auction: {}", e))?;

        Ok(())
    }

    async fn get_active_auctions(&self, limit: i64, offset: i64) -> Result<Vec<AuctionSummary>, String> {
        sqlx::query_as::<_, AuctionSummary>(
            "SELECT a.id, a.card_instance_id, a.seller_id, a.current_price, a.buyout_price, 
                    a.status, a.end_time, COUNT(b.id) as bid_count
             FROM auctions a
             LEFT JOIN bids b ON a.id = b.auction_id
             WHERE a.status = 'active' AND a.end_time > NOW()
             GROUP BY a.id
             ORDER BY a.end_time ASC
             LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch active auctions: {}", e))
    }

    async fn get_auctions_by_seller(&self, seller_id: UserId, limit: i64) -> Result<Vec<Auction>, String> {
        sqlx::query_as::<_, Auction>(
            "SELECT * FROM auctions WHERE seller_id = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(seller_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch seller auctions: {}", e))
    }

    async fn get_auctions_by_bidder(&self, bidder_id: UserId, limit: i64) -> Result<Vec<AuctionWithBids>, String> {
        let auction_ids: Vec<i64> = sqlx::query(
            "SELECT DISTINCT auction_id FROM bids WHERE bidder_id = $1 ORDER BY bid_time DESC LIMIT $2"
        )
        .bind(bidder_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch bidder auctions: {}", e))?
        .iter()
        .map(|row| row.get("auction_id"))
        .collect();

        let mut results = Vec::new();
        for auction_id in auction_ids {
            if let Some(auction_with_bids) = self.get_auction_with_bids(auction_id).await? {
                results.push(auction_with_bids);
            }
        }

        Ok(results)
    }

    async fn get_expired_auctions(&self) -> Result<Vec<Auction>, String> {
        sqlx::query_as::<_, Auction>(
            "SELECT * FROM auctions WHERE status = 'active' AND end_time <= NOW()"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch expired auctions: {}", e))
    }

    async fn create_bid(&self, bid: Bid) -> Result<Bid, String> {
        sqlx::query_as::<_, Bid>(
            "INSERT INTO bids (auction_id, bidder_id, amount, bid_time) 
             VALUES ($1, $2, $3, $4) 
             RETURNING *"
        )
        .bind(bid.auction_id)
        .bind(bid.bidder_id)
        .bind(bid.amount)
        .bind(bid.bid_time)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to create bid: {}", e))
    }

    async fn get_bids_for_auction(&self, auction_id: AuctionId) -> Result<Vec<Bid>, String> {
        sqlx::query_as::<_, Bid>(
            "SELECT * FROM bids WHERE auction_id = $1 ORDER BY bid_time ASC"
        )
        .bind(auction_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch bids: {}", e))
    }

    async fn get_bid_count(&self, auction_id: AuctionId) -> Result<i64, String> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM bids WHERE auction_id = $1")
            .bind(auction_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| format!("Failed to count bids: {}", e))?;

        Ok(row.get("count"))
    }

    async fn mark_winning_bid(&self, bid_id: BidId) -> Result<(), String> {
        sqlx::query("UPDATE bids SET is_winner = TRUE WHERE id = $1")
            .bind(bid_id)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to mark winning bid: {}", e))?;

        Ok(())
    }

    async fn is_card_in_active_auction(&self, card_instance_id: CardInstanceId) -> Result<bool, String> {
        let row = sqlx::query(
            "SELECT EXISTS(SELECT 1 FROM auctions WHERE card_instance_id = $1 AND status = 'active') as exists"
        )
        .bind(card_instance_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to check card auction status: {}", e))?;

        Ok(row.get("exists"))
    }
}
