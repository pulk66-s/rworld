use std::future::Future;

pub trait Storage<T> {
    fn save_one(&self, data: T) -> impl Future<Output = Result<T, String>> + Send;
    fn save_many(&self, data: Vec<T>) -> impl Future<Output = Result<Vec<T>, String>> + Send;
    fn find_one(&self, id: u32) -> impl Future<Output = Result<Option<T>, String>> + Send;
    fn find_many(&self, ids: Vec<u32>) -> impl Future<Output = Result<Vec<T>, String>> + Send;
    fn delete(&self, id: u32) -> impl Future<Output = Result<T, String>> + Send;
    fn delete_many(&self, ids: Vec<u32>) -> impl Future<Output = Result<Vec<T>, String>> + Send;
}
