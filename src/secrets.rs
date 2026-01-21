use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Summary information about a secret (returned from list operations)
#[derive(Debug, Clone, PartialEq)]
pub struct SecretSummary {
    pub name: String,
    pub arn: String,
}

/// Full secret details including the value
#[derive(Debug, Clone, PartialEq)]
pub struct SecretDetail {
    pub name: String,
    pub arn: String,
    pub value: String,
}

/// Error type for secrets operations
#[derive(Debug, Clone, PartialEq)]
pub enum SecretsError {
    NotFound(String),
    AlreadyExists(String),
    AccessDenied(String),
    Other(String),
}

impl std::fmt::Display for SecretsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecretsError::NotFound(name) => write!(f, "Secret not found: {}", name),
            SecretsError::AlreadyExists(name) => write!(f, "Secret already exists: {}", name),
            SecretsError::AccessDenied(msg) => write!(f, "Access denied: {}", msg),
            SecretsError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for SecretsError {}

/// Repository trait for secrets operations (enables dependency injection)
#[allow(async_fn_in_trait)]
pub trait SecretsRepository {
    async fn list(&self) -> Result<Vec<SecretSummary>, SecretsError>;
    async fn get(&self, name: &str) -> Result<SecretDetail, SecretsError>;
    async fn create(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError>;
    async fn update(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError>;
    async fn delete(&self, name: &str) -> Result<(), SecretsError>;
}

/// In-memory fake implementation for testing
#[derive(Debug, Clone, Default)]
pub struct FakeSecretsRepository {
    secrets: Arc<Mutex<HashMap<String, String>>>,
}

impl FakeSecretsRepository {
    pub fn new() -> Self {
        Self {
            secrets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Create a fake repository with pre-populated secrets
    pub fn with_secrets(secrets: Vec<(&str, &str)>) -> Self {
        let map: HashMap<String, String> = secrets
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Self {
            secrets: Arc::new(Mutex::new(map)),
        }
    }

    fn make_arn(name: &str) -> String {
        format!("arn:aws:secretsmanager:us-east-1:123456789012:secret:{name}")
    }
}

impl SecretsRepository for FakeSecretsRepository {
    async fn list(&self) -> Result<Vec<SecretSummary>, SecretsError> {
        let secrets = self.secrets.lock().unwrap();
        let mut result: Vec<SecretSummary> = secrets
            .keys()
            .map(|name| SecretSummary {
                name: name.clone(),
                arn: Self::make_arn(name),
            })
            .collect();
        result.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(result)
    }

    async fn get(&self, name: &str) -> Result<SecretDetail, SecretsError> {
        let secrets = self.secrets.lock().unwrap();
        match secrets.get(name) {
            Some(value) => Ok(SecretDetail {
                name: name.to_string(),
                arn: Self::make_arn(name),
                value: value.clone(),
            }),
            None => Err(SecretsError::NotFound(name.to_string())),
        }
    }

    async fn create(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError> {
        let mut secrets = self.secrets.lock().unwrap();
        if secrets.contains_key(name) {
            return Err(SecretsError::AlreadyExists(name.to_string()));
        }
        secrets.insert(name.to_string(), value.to_string());
        Ok(SecretDetail {
            name: name.to_string(),
            arn: Self::make_arn(name),
            value: value.to_string(),
        })
    }

    async fn update(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError> {
        let mut secrets = self.secrets.lock().unwrap();
        if !secrets.contains_key(name) {
            return Err(SecretsError::NotFound(name.to_string()));
        }
        secrets.insert(name.to_string(), value.to_string());
        Ok(SecretDetail {
            name: name.to_string(),
            arn: Self::make_arn(name),
            value: value.to_string(),
        })
    }

    async fn delete(&self, name: &str) -> Result<(), SecretsError> {
        let mut secrets = self.secrets.lock().unwrap();
        if secrets.remove(name).is_none() {
            return Err(SecretsError::NotFound(name.to_string()));
        }
        Ok(())
    }
}

/// AWS Secrets Manager implementation
pub struct AwsSecretsRepository {
    client: aws_sdk_secretsmanager::Client,
}

impl AwsSecretsRepository {
    pub async fn new() -> Self {
        let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
        let client = aws_sdk_secretsmanager::Client::new(&config);
        Self { client }
    }

    fn map_error(err: impl std::fmt::Display, name: &str) -> SecretsError {
        let msg = err.to_string();
        if msg.contains("ResourceNotFoundException") {
            SecretsError::NotFound(name.to_string())
        } else if msg.contains("ResourceExistsException") {
            SecretsError::AlreadyExists(name.to_string())
        } else if msg.contains("AccessDenied") {
            SecretsError::AccessDenied(msg)
        } else {
            SecretsError::Other(msg)
        }
    }
}

impl SecretsRepository for AwsSecretsRepository {
    async fn list(&self) -> Result<Vec<SecretSummary>, SecretsError> {
        let mut secrets = Vec::new();
        let mut next_token: Option<String> = None;

        loop {
            let mut req = self.client.list_secrets();
            if let Some(token) = next_token {
                req = req.next_token(token);
            }

            let resp = req
                .send()
                .await
                .map_err(|e| SecretsError::Other(e.to_string()))?;

            if let Some(list) = resp.secret_list {
                for secret in list {
                    if let (Some(name), Some(arn)) = (secret.name, secret.arn) {
                        secrets.push(SecretSummary { name, arn });
                    }
                }
            }

            next_token = resp.next_token;
            if next_token.is_none() {
                break;
            }
        }

        secrets.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(secrets)
    }

    async fn get(&self, name: &str) -> Result<SecretDetail, SecretsError> {
        let resp = self
            .client
            .get_secret_value()
            .secret_id(name)
            .send()
            .await
            .map_err(|e| Self::map_error(e, name))?;

        let secret_name = resp.name.unwrap_or_else(|| name.to_string());
        let arn = resp.arn.unwrap_or_default();
        let value = resp.secret_string.unwrap_or_default();

        Ok(SecretDetail {
            name: secret_name,
            arn,
            value,
        })
    }

    async fn create(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError> {
        let resp = self
            .client
            .create_secret()
            .name(name)
            .secret_string(value)
            .send()
            .await
            .map_err(|e| Self::map_error(e, name))?;

        let arn = resp.arn.unwrap_or_default();

        Ok(SecretDetail {
            name: name.to_string(),
            arn,
            value: value.to_string(),
        })
    }

    async fn update(&self, name: &str, value: &str) -> Result<SecretDetail, SecretsError> {
        let resp = self
            .client
            .put_secret_value()
            .secret_id(name)
            .secret_string(value)
            .send()
            .await
            .map_err(|e| Self::map_error(e, name))?;

        let arn = resp.arn.unwrap_or_default();

        Ok(SecretDetail {
            name: name.to_string(),
            arn,
            value: value.to_string(),
        })
    }

    async fn delete(&self, name: &str) -> Result<(), SecretsError> {
        self.client
            .delete_secret()
            .secret_id(name)
            .force_delete_without_recovery(true)
            .send()
            .await
            .map_err(|e| Self::map_error(e, name))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_list_empty() {
        let repo = FakeSecretsRepository::new();
        let result = repo.list().await.unwrap();
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn test_list_with_secrets() {
        let repo = FakeSecretsRepository::with_secrets(vec![
            ("prod/db/password", "secret1"),
            ("staging/api/key", "secret2"),
        ]);
        let result = repo.list().await.unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].name, "prod/db/password");
        assert_eq!(result[1].name, "staging/api/key");
    }

    #[tokio::test]
    async fn test_get_existing() {
        let repo = FakeSecretsRepository::with_secrets(vec![("my-secret", "my-value")]);
        let result = repo.get("my-secret").await.unwrap();
        assert_eq!(result.name, "my-secret");
        assert_eq!(result.value, "my-value");
    }

    #[tokio::test]
    async fn test_get_not_found() {
        let repo = FakeSecretsRepository::new();
        let result = repo.get("missing").await;
        assert!(matches!(result, Err(SecretsError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_create() {
        let repo = FakeSecretsRepository::new();
        let result = repo.create("new-secret", "new-value").await.unwrap();
        assert_eq!(result.name, "new-secret");
        assert_eq!(result.value, "new-value");

        // Verify it was stored
        let get_result = repo.get("new-secret").await.unwrap();
        assert_eq!(get_result.value, "new-value");
    }

    #[tokio::test]
    async fn test_create_already_exists() {
        let repo = FakeSecretsRepository::with_secrets(vec![("existing", "value")]);
        let result = repo.create("existing", "new-value").await;
        assert!(matches!(result, Err(SecretsError::AlreadyExists(_))));
    }

    #[tokio::test]
    async fn test_update() {
        let repo = FakeSecretsRepository::with_secrets(vec![("my-secret", "old-value")]);
        let result = repo.update("my-secret", "new-value").await.unwrap();
        assert_eq!(result.value, "new-value");

        // Verify it was updated
        let get_result = repo.get("my-secret").await.unwrap();
        assert_eq!(get_result.value, "new-value");
    }

    #[tokio::test]
    async fn test_update_not_found() {
        let repo = FakeSecretsRepository::new();
        let result = repo.update("missing", "value").await;
        assert!(matches!(result, Err(SecretsError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_delete() {
        let repo = FakeSecretsRepository::with_secrets(vec![("my-secret", "value")]);
        repo.delete("my-secret").await.unwrap();

        // Verify it was deleted
        let get_result = repo.get("my-secret").await;
        assert!(matches!(get_result, Err(SecretsError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_delete_not_found() {
        let repo = FakeSecretsRepository::new();
        let result = repo.delete("missing").await;
        assert!(matches!(result, Err(SecretsError::NotFound(_))));
    }
}
