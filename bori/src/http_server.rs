use auth::{AuthHttpPresenter, AuthServiceTrait};
use axum::Router;
use card_instance_inventory::CardInventoryHttpPresenter;
use common::start_http_server;
use inventory::InventoryStorage;
use user::{UserHttpPresenter, UserServiceTrait};

pub struct UnifiedHttpServer<U: UserServiceTrait, A: AuthServiceTrait, I: InventoryStorage> {
    user_presenter: UserHttpPresenter<U>,
    auth_presenter: AuthHttpPresenter<A>,
    card_inventory_presenter: CardInventoryHttpPresenter<I>,
}

impl<UserService, AuthService, InventoryService>
    UnifiedHttpServer<UserService, AuthService, InventoryService>
where
    UserService: UserServiceTrait + Send + Sync + Clone + 'static,
    AuthService: AuthServiceTrait + Send + Sync + Clone + 'static,
    InventoryService: InventoryStorage + Send + Sync + Clone + 'static,
{
    pub fn new(user: UserService, auth: AuthService, inventory: InventoryService) -> Self {
        Self {
            user_presenter: UserHttpPresenter::new(user),
            auth_presenter: AuthHttpPresenter::new(auth),
            card_inventory_presenter: CardInventoryHttpPresenter::new(inventory),
        }
    }

    pub async fn start(self, address: String) -> Result<(), String> {
        let router = Router::new()
            .merge(self.user_presenter.routes())
            .merge(self.auth_presenter.routes())
            .merge(self.card_inventory_presenter.routes());

        start_http_server(router, address).await
    }
}
