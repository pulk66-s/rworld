use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::region::Region;
use std::env;

#[derive(Clone)]
pub struct MinioService {
    bucket: Bucket,
}

impl MinioService {
    pub fn new() -> Result<Self, String> {
        let endpoint = env::var("MINIO_ENDPOINT").unwrap_or_else(|_| "http://localhost:9000".to_string());
        let access_key = env::var("MINIO_ACCESS_KEY").unwrap_or_else(|_| "minioadmin".to_string());
        let secret_key = env::var("MINIO_SECRET_KEY").unwrap_or_else(|_| "minioadmin".to_string());
        let bucket_name = env::var("MINIO_BUCKET").unwrap_or_else(|_| "helio-images".to_string());
        
        let region = Region::Custom {
            region: "us-east-1".to_string(),
            endpoint: endpoint.clone(),
        };

        let credentials = Credentials::new(
            Some(&access_key),
            Some(&secret_key),
            None,
            None,
            None,
        ).map_err(|e| format!("Failed to create credentials: {}", e))?;

        let bucket = Bucket::new(&bucket_name, region, credentials)
            .map_err(|e| format!("Failed to create bucket: {}", e))?
            .with_path_style();

        Ok(Self { bucket })
    }

    pub async fn upload_image(&self, file_name: &str, data: Vec<u8>, content_type: &str) -> Result<String, String> {
        let path = format!("images/{}", file_name);
        
        self.bucket
            .put_object_with_content_type(&path, &data, content_type)
            .await
            .map_err(|e| format!("Failed to upload image: {}", e))?;

        let url = format!("{}/{}/{}", self.bucket.url(), self.bucket.name(), path);
        Ok(url)
    }

    pub async fn get_image(&self, file_name: &str) -> Result<Vec<u8>, String> {
        let path = format!("images/{}", file_name);
        
        let result = self.bucket
            .get_object(&path)
            .await
            .map_err(|e| format!("Failed to get image: {}", e))?;

        Ok(result.bytes().to_vec())
    }

    pub async fn delete_image(&self, file_name: &str) -> Result<(), String> {
        let path = format!("images/{}", file_name);
        
        self.bucket
            .delete_object(&path)
            .await
            .map_err(|e| format!("Failed to delete image: {}", e))?;

        Ok(())
    }

    pub async fn list_images(&self, prefix: Option<&str>) -> Result<Vec<String>, String> {
        let path_prefix = match prefix {
            Some(p) => format!("images/{}", p),
            None => "images/".to_string(),
        };

        let results = self.bucket
            .list(path_prefix, None)
            .await
            .map_err(|e| format!("Failed to list images: {}", e))?;

        let mut files = Vec::new();
        for result in results {
            for object in result.contents {
                files.push(object.key);
            }
        }

        Ok(files)
    }

    pub async fn ensure_bucket_exists(&self) -> Result<(), String> {
        // Try to head the bucket to see if it exists
        match self.bucket.head_object("").await {
            Ok(_) => Ok(()),
            Err(_) => {
                // Bucket might not exist, but we can't create it via the S3 API easily
                // Log a warning
                eprintln!("Warning: Bucket '{}' might not exist. Please ensure it's created in MinIO.", self.bucket.name());
                Ok(())
            }
        }
    }

    pub fn get_public_url(&self, file_name: &str) -> String {
        format!("{}/{}/images/{}", self.bucket.url(), self.bucket.name(), file_name)
    }
}
