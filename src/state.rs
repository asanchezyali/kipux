use sqlx::PgPool;

use crate::services::claude;
use crate::sse::Bus;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub events: Bus,
    pub claude: claude::Client,
}
