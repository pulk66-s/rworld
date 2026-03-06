use auth::{AuthHttpPresenter, AuthServiceTrait};
use axum::Router;
use common::start_http_server;
use inventory::InventoryStorage;
use item_instance_inventory_svc::ItemInventoryHttpPresenter;
use user::{UserHttpPresenter, UserServiceTrait};
use wallet_svc::WalletGateway;
use fight_svc::FightGateway;

pub struct UnifiedGateway<U: UserServiceTrait, A: AuthServiceTrait, I: InventoryStorage> {
    user_presenter: UserHttpPresenter<U>,
    auth_presenter: AuthHttpPresenter<A>,
    item_inventory_presenter: ItemInventoryHttpPresenter<I>,
    wallet_gateway: WalletGateway,
    fight_gateway: FightGateway,
}

impl<UserService, AuthService, InventoryService>
    UnifiedGateway<UserService, AuthService, InventoryService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
    AuthService: AuthServiceTrait + Send + Sync + Clone + 'static,
    InventoryService: InventoryStorage + Send + Sync + Clone + 'static,
{
    pub fn new(user: UserService, auth: AuthService, inventory: InventoryService, wallet_gateway: WalletGateway, fight_gateway: FightGateway) -> Self {
        Self {
            user_presenter: UserHttpPresenter::new(user),
            auth_presenter: AuthHttpPresenter::new(auth),
            item_inventory_presenter: ItemInventoryHttpPresenter::new(inventory),
            wallet_gateway,
            fight_gateway,
        }
    }

    pub async fn start(self, address: String) -> Result<(), String> {
        let router = Router::new()
            .merge(self.user_presenter.routes())
            .merge(self.auth_presenter.routes())
            .merge(self.item_inventory_presenter.routes())
            .merge(self.wallet_gateway.routes())
            .merge(self.fight_gateway.routes());
        start_http_server(router, address).await
    }
}
