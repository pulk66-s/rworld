use anyhow::Result;
use s3::creds::Credentials;
use s3::{Bucket, Region};

#[derive(Clone)]
pub struct MinioClient {
    credentials: Credentials,
    region: Region,
}

#[derive(Debug, Clone)]
pub struct MinioConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub region: String,
}

impl MinioClient {
    pub fn new(config: MinioConfig) -> Result<Self> {
        let credentials = Credentials::new(
            Some(&config.access_key),
            Some(&config.secret_key),
            None,
            None,
            None,
        )?;

        let region = Region::Custom {
            region: config.region.clone(),
            endpoint: config.endpoint.clone(),
        };

        Ok(Self {
            credentials,
            region,
        })
    }

    pub fn get_bucket(&self, bucket_name: &str) -> Result<Bucket> {
        let mut bucket = Bucket::new(
            bucket_name,
            self.region.clone(),
            self.credentials.clone(),
        )?;
        
        // Disable SSL verification for insecure connections
        bucket = bucket.with_path_style();
        
        Ok(*bucket)
    }

    pub fn credentials(&self) -> &Credentials {
        &self.credentials
    }

    pub fn region(&self) -> &Region {
        &self.region
    }
}

impl Default for MinioConfig {
    fn default() -> Self {
        Self {
            endpoint: "http://localhost:9000".to_string(),
            access_key: "minioadmin".to_string(),
            secret_key: "minioadmin".to_string(),
            region: "us-east-1".to_string(),
        }
    }
}
