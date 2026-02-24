use anyhow::{Context, Result};

use crate::MinioClient;

#[derive(Clone)]
pub struct MinioService {
    client: MinioClient,
}

#[derive(Debug, Clone)]
pub struct ObjectInfo {
    pub name: String,
    pub size: u64,
    pub last_modified: String,
    pub e_tag: Option<String>,
}

impl MinioService {
    pub fn new(client: MinioClient) -> Self {
        Self { client }
    }

    /// Upload a file to a bucket
    pub async fn upload_object(
        &self,
        bucket_name: &str,
        object_name: &str,
        data: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<()> {
        let bucket = self.client.get_bucket(bucket_name)?;

        bucket
            .put_object_with_content_type(object_name, &data, content_type.unwrap_or("application/octet-stream"))
            .await
            .context("Failed to upload object")?;

        Ok(())
    }

    /// Download a file from a bucket
    pub async fn download_object(&self, bucket_name: &str, object_name: &str) -> Result<Vec<u8>> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let response = bucket
            .get_object(object_name)
            .await
            .context("Failed to download object")?;

        Ok(response.bytes().to_vec())
    }

    /// Delete an object from a bucket
    pub async fn delete_object(&self, bucket_name: &str, object_name: &str) -> Result<()> {
        let bucket = self.client.get_bucket(bucket_name)?;

        bucket
            .delete_object(object_name)
            .await
            .context("Failed to delete object")?;

        Ok(())
    }

    /// List objects in a bucket
    pub async fn list_objects(
        &self,
        bucket_name: &str,
        prefix: Option<&str>,
    ) -> Result<Vec<ObjectInfo>> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let results = bucket
            .list(prefix.unwrap_or("").to_string(), Some("/".to_string()))
            .await
            .context("Failed to list objects")?;

        let mut objects = Vec::new();
        for result in results {
            for obj in result.contents {
                objects.push(ObjectInfo {
                    name: obj.key,
                    size: obj.size,
                    last_modified: obj.last_modified,
                    e_tag: obj.e_tag,
                });
            }
        }

        Ok(objects)
    }

    /// Copy an object from one location to another
    pub async fn copy_object(
        &self,
        source_bucket: &str,
        source_object: &str,
        dest_bucket: &str,
        dest_object: &str,
    ) -> Result<()> {
        // Download from source
        let data = self.download_object(source_bucket, source_object).await?;

        // Upload to destination
        self.upload_object(dest_bucket, dest_object, data, None)
            .await?;

        Ok(())
    }

    /// Create a bucket
    pub async fn create_bucket(&self, bucket_name: &str) -> Result<()> {
        use s3::BucketConfiguration;
        
        let _response = s3::Bucket::create_with_path_style(
            bucket_name,
            self.client.region().clone(),
            self.client.credentials().clone(),
            BucketConfiguration::default(),
        )
        .await
        .context("Failed to create bucket")?;

        Ok(())
    }

    /// Delete a bucket
    pub async fn delete_bucket(&self, bucket_name: &str) -> Result<()> {
        let bucket = self.client.get_bucket(bucket_name)?;

        bucket
            .delete()
            .await
            .context("Failed to delete bucket")?;

        Ok(())
    }

    /// Check if a bucket exists
    pub async fn bucket_exists(&self, bucket_name: &str) -> Result<bool> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let exists = bucket
            .exists()
            .await
            .context("Failed to check bucket existence")?;

        Ok(exists)
    }

    /// Get object metadata (head object)
    pub async fn get_object_metadata(
        &self,
        bucket_name: &str,
        object_name: &str,
    ) -> Result<s3::serde_types::HeadObjectResult> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let (head, _status_code) = bucket
            .head_object(object_name)
            .await
            .context("Failed to get object metadata")?;

        Ok(head)
    }

    /// Get presigned URL for object download
    pub async fn get_presigned_url(
        &self,
        bucket_name: &str,
        object_name: &str,
        expiry_secs: u32,
    ) -> Result<String> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let url = bucket
            .presign_get(object_name, expiry_secs, None)
            .await
            .context("Failed to generate presigned URL")?;

        Ok(url)
    }

    /// Get presigned URL for object upload
    pub async fn get_presigned_put_url(
        &self,
        bucket_name: &str,
        object_name: &str,
        expiry_secs: u32,
    ) -> Result<String> {
        let bucket = self.client.get_bucket(bucket_name)?;

        let url = bucket
            .presign_put(object_name, expiry_secs, None, None)
            .await
            .context("Failed to generate presigned PUT URL")?;

        Ok(url)
    }
}

/// A struct that manages operations for a specific MinIO bucket
/// This provides a more ergonomic API when working with a single bucket
#[derive(Clone)]
pub struct MinioBucket {
    client: MinioClient,
    bucket_name: String,
}

impl MinioBucket {
    /// Create a new MinioBucket instance for managing a specific bucket
    pub fn new(client: MinioClient, bucket_name: impl Into<String>) -> Self {
        Self {
            client,
            bucket_name: bucket_name.into(),
        }
    }

    /// Get the bucket name
    pub fn name(&self) -> &str {
        &self.bucket_name
    }

    /// Create this bucket if it doesn't exist
    pub async fn create(&self) -> Result<()> {
        use s3::BucketConfiguration;
        
        let _response = s3::Bucket::create_with_path_style(
            &self.bucket_name,
            self.client.region().clone(),
            self.client.credentials().clone(),
            BucketConfiguration::default(),
        )
        .await
        .context("Failed to create bucket")?;

        Ok(())
    }

    /// Delete this bucket
    pub async fn delete(&self) -> Result<()> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        bucket
            .delete()
            .await
            .context("Failed to delete bucket")?;

        Ok(())
    }

    /// Check if this bucket exists
    pub async fn exists(&self) -> Result<bool> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let exists = bucket
            .exists()
            .await
            .context("Failed to check bucket existence")?;

        Ok(exists)
    }

    /// Upload an object to this bucket
    pub async fn upload(
        &self,
        object_name: &str,
        data: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<()> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        bucket
            .put_object_with_content_type(
                object_name,
                &data,
                content_type.unwrap_or("application/octet-stream"),
            )
            .await
            .context("Failed to upload object")?;

        Ok(())
    }

    /// Download an object from this bucket
    pub async fn download(&self, object_name: &str) -> Result<Vec<u8>> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let response = bucket
            .get_object(object_name)
            .await
            .context("Failed to download object")?;

        Ok(response.bytes().to_vec())
    }

    /// Delete an object from this bucket
    pub async fn delete_object(&self, object_name: &str) -> Result<()> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        bucket
            .delete_object(object_name)
            .await
            .context("Failed to delete object")?;

        Ok(())
    }

    /// Delete multiple objects from this bucket
    pub async fn delete_objects(&self, object_names: Vec<&str>) -> Result<()> {
        for object_name in object_names {
            self.delete_object(object_name).await?;
        }
        Ok(())
    }

    /// List objects in this bucket with optional prefix filter
    pub async fn list(&self, prefix: Option<&str>) -> Result<Vec<ObjectInfo>> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let results = bucket
            .list(prefix.unwrap_or("").to_string(), Some("/".to_string()))
            .await
            .context("Failed to list objects")?;

        let mut objects = Vec::new();
        for result in results {
            for obj in result.contents {
                objects.push(ObjectInfo {
                    name: obj.key,
                    size: obj.size,
                    last_modified: obj.last_modified,
                    e_tag: obj.e_tag,
                });
            }
        }

        Ok(objects)
    }

    /// List all objects in this bucket
    pub async fn list_all(&self) -> Result<Vec<ObjectInfo>> {
        self.list(None).await
    }

    /// Copy an object within this bucket
    pub async fn copy_within(&self, source_object: &str, dest_object: &str) -> Result<()> {
        let data = self.download(source_object).await?;
        self.upload(dest_object, data, None).await?;
        Ok(())
    }

    /// Copy an object from this bucket to another bucket
    pub async fn copy_to(
        &self,
        source_object: &str,
        dest_bucket: &MinioBucket,
        dest_object: &str,
    ) -> Result<()> {
        let data = self.download(source_object).await?;
        dest_bucket.upload(dest_object, data, None).await?;
        Ok(())
    }

    /// Copy an object from another bucket to this bucket
    pub async fn copy_from(
        &self,
        source_bucket: &MinioBucket,
        source_object: &str,
        dest_object: &str,
    ) -> Result<()> {
        let data = source_bucket.download(source_object).await?;
        self.upload(dest_object, data, None).await?;
        Ok(())
    }

    /// Get metadata for an object in this bucket
    pub async fn get_metadata(&self, object_name: &str) -> Result<s3::serde_types::HeadObjectResult> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let (head, _status_code) = bucket
            .head_object(object_name)
            .await
            .context("Failed to get object metadata")?;

        Ok(head)
    }

    /// Check if an object exists in this bucket
    pub async fn object_exists(&self, object_name: &str) -> Result<bool> {
        match self.get_metadata(object_name).await {
            Ok(_) => Ok(true),
            Err(e) => {
                let err_str = e.to_string();
                if err_str.contains("404") || err_str.contains("NoSuchKey") {
                    Ok(false)
                } else {
                    Err(e)
                }
            }
        }
    }

    /// Get a presigned URL for downloading an object from this bucket
    pub async fn presigned_get_url(&self, object_name: &str, expiry_secs: u32) -> Result<String> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let url = bucket
            .presign_get(object_name, expiry_secs, None)
            .await
            .context("Failed to generate presigned URL")?;

        Ok(url)
    }

    /// Get a presigned URL for uploading an object to this bucket
    pub async fn presigned_put_url(&self, object_name: &str, expiry_secs: u32) -> Result<String> {
        let bucket = self.client.get_bucket(&self.bucket_name)?;

        let url = bucket
            .presign_put(object_name, expiry_secs, None, None)
            .await
            .context("Failed to generate presigned PUT URL")?;

        Ok(url)
    }

    /// Get the size of an object in bytes
    pub async fn get_object_size(&self, object_name: &str) -> Result<u64> {
        let metadata = self.get_metadata(object_name).await?;
        let size = metadata
            .content_length
            .ok_or_else(|| anyhow::anyhow!("No content length available"))?;
        Ok(size as u64)
    }

    /// Get the content type of an object
    pub async fn get_content_type(&self, object_name: &str) -> Result<Option<String>> {
        let metadata = self.get_metadata(object_name).await?;
        Ok(metadata.content_type)
    }

    /// Upload a string as an object
    pub async fn upload_string(
        &self,
        object_name: &str,
        content: &str,
        content_type: Option<&str>,
    ) -> Result<()> {
        self.upload(object_name, content.as_bytes().to_vec(), content_type)
            .await
    }

    /// Download an object and return it as a string
    pub async fn download_string(&self, object_name: &str) -> Result<String> {
        let data = self.download(object_name).await?;
        String::from_utf8(data).context("Failed to convert object data to string")
    }

    /// Upload JSON data to this bucket
    pub async fn upload_json<T: serde::Serialize>(
        &self,
        object_name: &str,
        data: &T,
    ) -> Result<()> {
        let json = serde_json::to_vec(data).context("Failed to serialize JSON")?;
        self.upload(object_name, json, Some("application/json"))
            .await
    }

    /// Download and parse JSON data from this bucket
    pub async fn download_json<T: serde::de::DeserializeOwned>(
        &self,
        object_name: &str,
    ) -> Result<T> {
        let data = self.download(object_name).await?;
        serde_json::from_slice(&data).context("Failed to deserialize JSON")
    }
}
