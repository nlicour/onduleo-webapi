use azure_core::credentials::TokenCredential;
use std::sync::Arc;
use std::time::Duration;
use tiberius::{Client, Config};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

/// Azure AD scope for Azure SQL Database.
const SQL_SCOPE: &str = "https://database.windows.net/.default";

/// AAD tokens typically live 60–90 min. Recycle pooled connections at 50 min
/// so a connection never outlives its token.
const MAX_LIFETIME: Duration = Duration::from_secs(50 * 60);

type PooledClient = Client<Compat<TcpStream>>;
type DbError = Box<dyn std::error::Error + Send + Sync>;

/// bb8 connection manager — creates tiberius connections with a fresh AAD token.
#[derive(Clone)]
pub struct TiberiusManager {
    credential: Arc<dyn TokenCredential>,
    config_template: Config,
}

impl bb8::ManageConnection for TiberiusManager {
    type Connection = PooledClient;
    type Error = DbError;

    async fn connect(&self) -> Result<Self::Connection, Self::Error> {
        let token = self.credential.get_token(&[SQL_SCOPE], None).await?;

        let mut config = self.config_template.clone();
        config.authentication(tiberius::AuthMethod::aad_token(token.token.secret()));

        let tcp = TcpStream::connect(config.get_addr()).await?;
        tcp.set_nodelay(true)?;

        let client = Client::connect(config, tcp.compat_write()).await?;
        Ok(client)
    }

    async fn is_valid(&self, conn: &mut Self::Connection) -> Result<(), Self::Error> {
        conn.simple_query("SELECT 1").await?;
        Ok(())
    }

    fn has_broken(&self, _conn: &mut Self::Connection) -> bool {
        false
    }
}

/// Shared DB state injected into Axum handlers via `State<AppState>`.
///
/// Holds a connection pool so HTTP handlers reuse live connections
/// instead of paying ~500ms for a fresh TCP+TLS+TDS handshake each time.
pub struct DbState {
    pool: bb8::Pool<TiberiusManager>,
}

pub type AppState = Arc<DbState>;

impl DbState {
    pub async fn new(
        credential: Arc<dyn TokenCredential>,
        config_template: Config,
    ) -> Result<Self, DbError> {
        let manager = TiberiusManager {
            credential,
            config_template,
        };

        let pool = bb8::Pool::builder()
            .max_size(10)
            .max_lifetime(Some(MAX_LIFETIME))
            .build(manager)
            .await?;

        Ok(Self { pool })
    }

    /// Get a pooled connection. Cheap when a healthy connection is available.
    pub async fn get(&self) -> Result<bb8::PooledConnection<'_, TiberiusManager>, DbError> {
        self.pool.get().await.map_err(|e| match e {
            bb8::RunError::TimedOut => "pool connection timeout".into(),
            bb8::RunError::User(err) => err,
        })
    }
}
