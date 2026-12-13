use azure_core::credentials::TokenCredential;
use azure_identity::DeveloperToolsCredential;
use std::sync::Arc;
use tiberius::{Client, Config};
use tokio::net::TcpStream;
use tokio_util::compat::TokioAsyncWriteCompatExt;

/// Azure AD scope for Azure SQL Database.
const SQL_SCOPE: &str = "https://database.windows.net/.default";

/// Shared DB state injected into Axum handlers via `State<AppState>`.
///
/// Holds the credential (which manages token refresh internally) and a
/// template `Config` with host/port/database — but **no token**.
pub struct DbState {
    credential: Arc<DeveloperToolsCredential>,
    config_template: Config,
}

pub type AppState = Arc<DbState>;

impl DbState {
    pub fn new(credential: Arc<DeveloperToolsCredential>, config_template: Config) -> Self {
        Self {
            credential,
            config_template,
        }
    }

    /// Open a new SQL connection using a freshly acquired AAD token.
    ///
    /// The token is fetched on every call so it is never stale.
    /// The credential's internal cache makes this cheap when the token
    /// is still valid.
    pub async fn connect(&self) -> Result<Client<tokio_util::compat::Compat<TcpStream>>, Box<dyn std::error::Error + Send + Sync>> {
        let token = self.credential.get_token(&[SQL_SCOPE], None).await?;

        let mut config = self.config_template.clone();
        config.authentication(tiberius::AuthMethod::aad_token(token.token.secret()));

        let tcp = TcpStream::connect(config.get_addr()).await?;
        tcp.set_nodelay(true)?;

        let client = Client::connect(config, tcp.compat_write()).await?;
        Ok(client)
    }
}
