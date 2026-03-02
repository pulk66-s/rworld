use crate::{
    Auction, AuctionId, AuctionStorage, AuctionSummary, AuctionWithBids, Bid, CardInstanceId, Price, UserId,
};
use std::future::Future;
use std::sync::Arc;

pub trait AuctionServiceTrait: Send + Sync {
    /// Create a new auction
    fn create_auction(
        &self,
        seller_id: UserId,
        card_instance_id: CardInstanceId,
        starting_price: Price,
        buyout_price: Option<Price>,
        duration_hours: i64,
    ) -> impl Future<Output = Result<Auction, String>> + Send;

    /// Get auction details
    fn get_auction(&self, auction_id: AuctionId) -> impl Future<Output = Result<Option<Auction>, String>> + Send;

    /// Get auction with all bids
    fn get_auction_with_bids(&self, auction_id: AuctionId) -> impl Future<Output = Result<Option<AuctionWithBids>, String>> + Send;

    /// Place a bid on an auction
    fn place_bid(
        &self,
        auction_id: AuctionId,
        bidder_id: UserId,
        amount: Price,
    ) -> impl Future<Output = Result<Bid, String>> + Send;

    /// Cancel an auction (only seller, only if no bids)
    fn cancel_auction(&self, auction_id: AuctionId, user_id: UserId) -> impl Future<Output = Result<(), String>> + Send;

    /// Get all active auctions
    fn get_active_auctions(&self, limit: i64, offset: i64) -> impl Future<Output = Result<Vec<AuctionSummary>, String>> + Send;

    /// Get auctions by seller
    fn get_seller_auctions(&self, seller_id: UserId) -> impl Future<Output = Result<Vec<Auction>, String>> + Send;

    /// Get auctions user has bid on
    fn get_bidder_auctions(&self, bidder_id: UserId) -> impl Future<Output = Result<Vec<AuctionWithBids>, String>> + Send;

    /// Process expired auctions (should be called periodically)
    fn process_expired_auctions(&self) -> impl Future<Output = Result<Vec<Auction>, String>> + Send;
}

#[derive(Clone)]
pub struct AuctionService<S: AuctionStorage> {
    storage: Arc<S>,
}

impl<S: AuctionStorage> AuctionService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }
}

impl<S: AuctionStorage + 'static> AuctionServiceTrait for AuctionService<S> {
    async fn create_auction(
        &self,
        seller_id: UserId,
        card_instance_id: CardInstanceId,
        starting_price: Price,
        buyout_price: Option<Price>,
        duration_hours: i64,
    ) -> Result<Auction, String> {
        // Validate duration
        if duration_hours < 1 || duration_hours > 168 {
            return Err("Duration must be between 1 and 168 hours (7 days)".to_string());
        }

        // Check if card is already in an active auction
        if self.storage.is_card_in_active_auction(card_instance_id).await? {
            return Err("Card is already in an active auction".to_string());
        }

        // TODO: Verify seller owns the card instance
        // This would require integration with card_instance_inventory_svc
        // For now, we trust the seller_id

        let auction = Auction::new(
            card_instance_id,
            seller_id,
            starting_price,
            buyout_price,
            duration_hours,
        )?;

        let created_auction = self.storage.create_auction(auction).await?;

        Ok(created_auction)
    }

    async fn get_auction(&self, auction_id: AuctionId) -> Result<Option<Auction>, String> {
        self.storage.get_auction(auction_id).await
    }

    async fn get_auction_with_bids(&self, auction_id: AuctionId) -> Result<Option<AuctionWithBids>, String> {
        self.storage.get_auction_with_bids(auction_id).await
    }

    async fn place_bid(
        &self,
        auction_id: AuctionId,
        bidder_id: UserId,
        amount: Price,
    ) -> Result<Bid, String> {
        // Get the auction
        let mut auction = self
            .storage
            .get_auction(auction_id)
            .await?
            .ok_or_else(|| "Auction not found".to_string())?;

        // Validate and place bid
        let is_buyout = auction.place_bid(bidder_id, amount)?;

        // Create bid record
        let bid = Bid::new(auction_id, bidder_id, amount);
        let created_bid = self.storage.create_bid(bid).await?;

        // Update auction
        self.storage.update_auction(&auction).await?;

        // If it's a buyout, mark the bid as winner
        if is_buyout {
            self.storage.mark_winning_bid(created_bid.id).await?;
        }

        Ok(created_bid)
    }

    async fn cancel_auction(&self, auction_id: AuctionId, user_id: UserId) -> Result<(), String> {
        let mut auction = self
            .storage
            .get_auction(auction_id)
            .await?
            .ok_or_else(|| "Auction not found".to_string())?;

        auction.cancel(user_id)?;

        self.storage.update_auction(&auction).await?;

        Ok(())
    }

    async fn get_active_auctions(&self, limit: i64, offset: i64) -> Result<Vec<AuctionSummary>, String> {
        let limit = limit.min(100).max(1); // Cap at 100
        self.storage.get_active_auctions(limit, offset).await
    }

    async fn get_seller_auctions(&self, seller_id: UserId) -> Result<Vec<Auction>, String> {
        self.storage.get_auctions_by_seller(seller_id, 50).await
    }

    async fn get_bidder_auctions(&self, bidder_id: UserId) -> Result<Vec<AuctionWithBids>, String> {
        self.storage.get_auctions_by_bidder(bidder_id, 50).await
    }

    async fn process_expired_auctions(&self) -> Result<Vec<Auction>, String> {
        let expired_auctions = self.storage.get_expired_auctions().await?;
        let mut processed = Vec::new();

        for mut auction in expired_auctions {
            // Complete the auction
            if auction.complete().is_ok() {
                self.storage.update_auction(&auction).await?;

                // Mark the winning bid if there is one
                if let Some(winner_id) = auction.winner_id {
                    // Find the winning bid
                    let bids = self.storage.get_bids_for_auction(auction.id).await?;
                    if let Some(winning_bid) = bids.iter().find(|b| b.bidder_id == winner_id && b.amount == auction.current_price) {
                        self.storage.mark_winning_bid(winning_bid.id).await?;
                    }
                }

                processed.push(auction);
            }
        }

        Ok(processed)
    }
}
