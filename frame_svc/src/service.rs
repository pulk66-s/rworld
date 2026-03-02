use common::Storage;

use crate::Frame;

pub trait FrameRepository: Storage<Frame> {}

impl<T> FrameRepository for T where T: Storage<Frame> {}

pub trait FrameServiceTrait: Send + Sync {
	fn get_frame_by_id(
		&self,
		frame_id: u32,
	) -> impl std::future::Future<Output = Result<Option<Frame>, String>> + Send;
	fn get_frames_by_ids(
		&self,
		frame_ids: Vec<u32>,
	) -> impl std::future::Future<Output = Result<Vec<Frame>, String>> + Send;
	fn create_frame(
		&self,
		frame: Frame,
	) -> impl std::future::Future<Output = Result<Frame, String>> + Send;
	fn create_frames(
		&self,
		frames: Vec<Frame>,
	) -> impl std::future::Future<Output = Result<Vec<Frame>, String>> + Send;
	fn delete_frame(
		&self,
		frame_id: u32,
	) -> impl std::future::Future<Output = Result<Frame, String>> + Send;
	fn delete_frames(
		&self,
		frame_ids: Vec<u32>,
	) -> impl std::future::Future<Output = Result<Vec<Frame>, String>> + Send;
}

#[derive(Clone)]
pub struct FrameService<T: FrameRepository> {
	handler: T,
}

impl<T> FrameService<T>
where
	T: FrameRepository + Send + Sync + Clone,
{
	pub fn new(handler: T) -> Self {
		Self { handler }
	}
}

impl<T> FrameServiceTrait for FrameService<T>
where
	T: FrameRepository + Send + Sync + Clone,
{
	async fn get_frame_by_id(&self, frame_id: u32) -> Result<Option<Frame>, String> {
		self.handler.find_one(frame_id).await
	}

	async fn get_frames_by_ids(&self, frame_ids: Vec<u32>) -> Result<Vec<Frame>, String> {
		self.handler.find_many(frame_ids).await
	}

	async fn create_frame(&self, frame: Frame) -> Result<Frame, String> {
		self.handler.save_one(frame).await
	}

	async fn create_frames(&self, frames: Vec<Frame>) -> Result<Vec<Frame>, String> {
		self.handler.save_many(frames).await
	}

	async fn delete_frame(&self, frame_id: u32) -> Result<Frame, String> {
		self.handler.delete(frame_id).await
	}

	async fn delete_frames(&self, frame_ids: Vec<u32>) -> Result<Vec<Frame>, String> {
		self.handler.delete_many(frame_ids).await
	}
}
