use auction_svc::AuctionGateway;
use trading_svc::TradeGateway;
use wishlist_svc::WishlistGateway;
use album_svc::AlbumGateway;
use auth::{AuthHttpPresenter, AuthServiceTrait};
use axum::Router;
use card::CardGateway;
use card_instance::CardInstanceGateway;
use card_instance_inventory::CardInventoryHttpPresenter;
use common::start_http_server;
use inventory::InventoryStorage;
use user::{UserHttpPresenter, UserServiceTrait};
use user_permission_svc::PermissionGateway;
use crate::minio_gateway::MinioGateway;

pub struct UnifiedHttpServer<U: UserServiceTrait, A: AuthServiceTrait, I: InventoryStorage> {
    user_presenter: UserHttpPresenter<U>,
    auth_presenter: AuthHttpPresenter<A>,
    card_inventory_presenter: CardInventoryHttpPresenter<I>,
    card_gateway: CardGateway,
    card_instance_gateway: CardInstanceGateway,
    auction_gateway: AuctionGateway,
    trade_gateway: TradeGateway,
    wishlist_gateway: WishlistGateway,
    album_gateway: AlbumGateway,
    permission_gateway: PermissionGateway,
    minio_gateway: MinioGateway,
}

impl<UserService, AuthService, InventoryService>
    UnifiedHttpServer<UserService, AuthService, InventoryService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
    AuthService: AuthServiceTrait + Send + Sync + Clone + 'static,
    InventoryService: InventoryStorage + Send + Sync + Clone + 'static,
{
    pub fn new(user: UserService, auth: AuthService, inventory: InventoryService, card_gateway: CardGateway, card_instance_gateway: CardInstanceGateway, auction_gateway: AuctionGateway, trade_gateway: TradeGateway, wishlist_gateway: WishlistGateway, album_gateway: AlbumGateway, permission_gateway: PermissionGateway, minio_gateway: MinioGateway) -> Self {
        Self {
            user_presenter: UserHttpPresenter::new(user),
            auth_presenter: AuthHttpPresenter::new(auth),
            card_inventory_presenter: CardInventoryHttpPresenter::new(inventory),
            card_gateway,
            card_instance_gateway,
            auction_gateway,
            trade_gateway,
            wishlist_gateway,
            album_gateway,
            permission_gateway,
            minio_gateway,
        }
    }

    pub async fn start(self, address: String) -> Result<(), String> {
        let router = Router::new()
            .merge(crate::healthcheck::routes())
            .merge(self.user_presenter.routes())
            .merge(self.auth_presenter.routes())
            .merge(self.card_gateway.routes())
            .merge(self.card_instance_gateway.routes())
            .merge(self.card_inventory_presenter.routes())
            .merge(self.auction_gateway.routes())
            .merge(self.trade_gateway.routes())
            .merge(self.wishlist_gateway.routes())
            .merge(self.album_gateway.routes())
            .merge(self.permission_gateway.routes())
            .merge(self.minio_gateway.routes());

        start_http_server(router, address).await
    }
}
