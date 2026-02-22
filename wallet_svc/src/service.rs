use common::Storage;

use crate::{CurrencyStorage, GenericCurrency};

pub trait CurrencyRepository: Storage<GenericCurrency> + Send + Sync {
    fn find_by_code(
        &self,
        code: &str,
    ) -> impl std::future::Future<Output = Result<Option<GenericCurrency>, String>> + Send;

    fn list_all(
        &self,
    ) -> impl std::future::Future<Output = Result<Vec<GenericCurrency>, String>> + Send;

    fn update_currency(
        &self,
        id: u32,
        name: String,
        code: String,
    ) -> impl std::future::Future<Output = Result<GenericCurrency, String>> + Send;
}

impl CurrencyRepository for CurrencyStorage {
    async fn find_by_code(&self, code: &str) -> Result<Option<GenericCurrency>, String> {
        self.find_by_code(code).await
    }

    async fn list_all(&self) -> Result<Vec<GenericCurrency>, String> {
        self.list_all().await
    }

    async fn update_currency(
        &self,
        id: u32,
        name: String,
        code: String,
    ) -> Result<GenericCurrency, String> {
        self.update_currency(id, name, code).await
    }
}

pub trait CurrencyServiceTrait: Send + Sync {
    fn get_currency_by_id(
        &self,
        currency_id: u32,
    ) -> impl std::future::Future<Output = Result<Option<GenericCurrency>, String>> + Send;

    fn get_currency_by_code(
        &self,
        code: &str,
    ) -> impl std::future::Future<Output = Result<Option<GenericCurrency>, String>> + Send;

    fn list_currencies(
        &self,
    ) -> impl std::future::Future<Output = Result<Vec<GenericCurrency>, String>> + Send;

    fn create_currency(
        &self,
        currency: GenericCurrency,
    ) -> impl std::future::Future<Output = Result<GenericCurrency, String>> + Send;

    fn update_currency(
        &self,
        currency_id: u32,
        name: String,
        code: String,
    ) -> impl std::future::Future<Output = Result<GenericCurrency, String>> + Send;

    fn delete_currency(
        &self,
        currency_id: u32,
    ) -> impl std::future::Future<Output = Result<GenericCurrency, String>> + Send;
}

#[derive(Clone)]
pub struct CurrencyService<T: CurrencyRepository> {
    handler: T,
}

impl<T> CurrencyService<T>
where
    T: CurrencyRepository + Send + Sync + Clone,
{
    pub fn new(handler: T) -> Self {
        Self { handler }
    }
}

impl<T> CurrencyServiceTrait for CurrencyService<T>
where
    T: CurrencyRepository + Send + Sync + Clone,
{
    async fn get_currency_by_id(&self, currency_id: u32) -> Result<Option<GenericCurrency>, String> {
        self.handler.find_one(currency_id).await
    }

    async fn get_currency_by_code(&self, code: &str) -> Result<Option<GenericCurrency>, String> {
        self.handler.find_by_code(code).await
    }

    async fn list_currencies(&self) -> Result<Vec<GenericCurrency>, String> {
        self.handler.list_all().await
    }

    async fn create_currency(&self, currency: GenericCurrency) -> Result<GenericCurrency, String> {
        self.handler.save_one(currency).await
    }

    async fn update_currency(
        &self,
        currency_id: u32,
        name: String,
        code: String,
    ) -> Result<GenericCurrency, String> {
        self.handler.update_currency(currency_id, name, code).await
    }

    async fn delete_currency(&self, currency_id: u32) -> Result<GenericCurrency, String> {
        self.handler.delete(currency_id).await
    }
}
