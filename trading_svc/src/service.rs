use crate::{CardInstanceId, Trade, TradeId, TradeStorage, TradeSummary, UserId};
use std::future::Future;
use std::sync::Arc;

pub trait TradeServiceTrait: Send + Sync {
    /// Create a new trade offer
    fn create_trade(
        &self,
        initiator_id: UserId,
        recipient_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Get a trade by ID
    fn get_trade(&self, trade_id: TradeId, user_id: UserId) -> impl Future<Output = Result<Option<Trade>, String>> + Send;

    /// Approve a trade (as initiator or recipient)
    fn approve_trade(&self, trade_id: TradeId, user_id: UserId) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Counter-offer on a trade (modify the terms)
    fn counter_offer(
        &self,
        trade_id: TradeId,
        user_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Reject a trade
    fn reject_trade(&self, trade_id: TradeId, user_id: UserId) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Cancel a trade (initiator only)
    fn cancel_trade(&self, trade_id: TradeId, user_id: UserId) -> impl Future<Output = Result<Trade, String>> + Send;

    /// Get all trades for a user
    fn get_user_trades(&self, user_id: UserId) -> impl Future<Output = Result<Vec<Trade>, String>> + Send;

    /// Get pending trades for a user (awaiting their action)
    fn get_pending_trades(&self, user_id: UserId) -> impl Future<Output = Result<Vec<Trade>, String>> + Send;

    /// Get trade history for a user
    fn get_trade_history(&self, user_id: UserId) -> impl Future<Output = Result<Vec<TradeSummary>, String>> + Send;

    /// Execute an approved trade (transfer items)
    fn execute_trade(&self, trade_id: TradeId) -> impl Future<Output = Result<Trade, String>> + Send;
}

#[derive(Clone)]
pub struct TradeService<S: TradeStorage> {
    storage: Arc<S>,
}

impl<S: TradeStorage> TradeService<S> {
    pub fn new(storage: S) -> Self {
        Self {
            storage: Arc::new(storage),
        }
    }

    /// Verify user is part of the trade
    fn verify_user_in_trade(trade: &Trade, user_id: UserId) -> Result<(), String> {
        if user_id != trade.initiator_id && user_id != trade.recipient_id {
            return Err("User is not part of this trade".to_string());
        }
        Ok(())
    }
}

impl<S: TradeStorage + 'static> TradeServiceTrait for TradeService<S> {
    async fn create_trade(
        &self,
        initiator_id: UserId,
        recipient_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> Result<Trade, String> {
        // Check for too many active trades between these users
        let active_count = self.storage.get_active_trade_count(initiator_id, recipient_id).await?;
        if active_count >= 5 {
            return Err("Too many active trades between these users. Please complete or cancel existing trades.".to_string());
        }

        // TODO: Verify initiator owns the cards they're offering
        // TODO: Verify recipient owns the cards being requested (if specified)

        // Create the trade
        let trade = Trade::new(
            initiator_id,
            recipient_id,
            initiator_cards,
            recipient_cards,
            message,
        )?;

        self.storage.create_trade(&trade).await
    }

    async fn get_trade(&self, trade_id: TradeId, user_id: UserId) -> Result<Option<Trade>, String> {
        let trade = self.storage.get_trade(trade_id).await?;

        if let Some(ref t) = trade {
            Self::verify_user_in_trade(t, user_id)?;
        }

        Ok(trade)
    }

    async fn approve_trade(&self, trade_id: TradeId, user_id: UserId) -> Result<Trade, String> {
        let mut trade = self
            .storage
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| "Trade not found".to_string())?;

        Self::verify_user_in_trade(&trade, user_id)?;

        trade.approve(user_id)?;

        // If fully approved, it will be marked as Approved in the domain model
        let updated_trade = self.storage.update_trade(&trade).await?;

        Ok(updated_trade)
    }

    async fn counter_offer(
        &self,
        trade_id: TradeId,
        user_id: UserId,
        initiator_cards: Vec<CardInstanceId>,
        recipient_cards: Vec<CardInstanceId>,
        message: Option<String>,
    ) -> Result<Trade, String> {
        let mut trade = self
            .storage
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| "Trade not found".to_string())?;

        Self::verify_user_in_trade(&trade, user_id)?;

        // TODO: Verify user owns the cards they're offering

        trade.counter_offer(user_id, initiator_cards, recipient_cards, message)?;

        let updated_trade = self.storage.update_trade(&trade).await?;

        Ok(updated_trade)
    }

    async fn reject_trade(&self, trade_id: TradeId, user_id: UserId) -> Result<Trade, String> {
        let mut trade = self
            .storage
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| "Trade not found".to_string())?;

        Self::verify_user_in_trade(&trade, user_id)?;

        trade.reject(user_id)?;

        let updated_trade = self.storage.update_trade(&trade).await?;

        Ok(updated_trade)
    }

    async fn cancel_trade(&self, trade_id: TradeId, user_id: UserId) -> Result<Trade, String> {
        let mut trade = self
            .storage
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| "Trade not found".to_string())?;

        trade.cancel(user_id)?;

        let updated_trade = self.storage.update_trade(&trade).await?;

        Ok(updated_trade)
    }

    async fn get_user_trades(&self, user_id: UserId) -> Result<Vec<Trade>, String> {
        self.storage.get_user_trades(user_id).await
    }

    async fn get_pending_trades(&self, user_id: UserId) -> Result<Vec<Trade>, String> {
        self.storage.get_pending_trades(user_id).await
    }

    async fn get_trade_history(&self, user_id: UserId) -> Result<Vec<TradeSummary>, String> {
        self.storage.get_trade_history(user_id).await
    }

    async fn execute_trade(&self, trade_id: TradeId) -> Result<Trade, String> {
        let mut trade = self
            .storage
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| "Trade not found".to_string())?;

        // TODO: Actually transfer the items between users
        // This should:
        // 1. Remove cards from initiator's inventory and add to recipient
        // 2. Remove cards from recipient's inventory and add to initiator
        // 3. Verify ownership before transfer
        // 4. Handle transaction rollback on failure

        trade.complete()?;

        let updated_trade = self.storage.update_trade(&trade).await?;

        Ok(updated_trade)
    }
}
