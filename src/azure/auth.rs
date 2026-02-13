use azure_core::credentials::TokenCredential;
use azure_identity::AzureCliCredential;
use std::sync::Arc;

/// Azure authentication provider using the DefaultAzureCredential chain.
///
/// Credential resolution order: Environment → ManagedIdentity → AzureCLI.
pub struct AzureAuthProvider {
    credential: Arc<dyn TokenCredential>,
}

const ARM_SCOPE: &str = "https://management.azure.com/.default";

impl AzureAuthProvider {
    /// Create a new auth provider using the default credential chain.
    pub fn new() -> anyhow::Result<Self> {
        let credential: Arc<dyn TokenCredential> = AzureCliCredential::new(Default::default())
            .map_err(|e| anyhow::anyhow!("Failed to create credential: {e}"))?;
        Ok(Self { credential })
    }

    /// Return a clone of the underlying credential for SDK clients.
    pub fn credential(&self) -> Arc<dyn TokenCredential> {
        self.credential.clone()
    }

    /// Acquire a bearer token for Azure Resource Manager.
    pub async fn get_token(&self) -> anyhow::Result<String> {
        let token = self
            .credential
            .get_token(&[ARM_SCOPE], None)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to acquire ARM token: {e}"))?;
        Ok(token.token.secret().to_string())
    }
}
