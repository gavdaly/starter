use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentUser {
    pub id: i64,
    pub email: String,
    pub session_token: String,
    pub session_expires_at: OffsetDateTime,
}

#[cfg(feature = "ssr")]
impl CurrentUser {
    pub async fn get_from_session(session_token: &str) -> Option<Self> {
        let pool = crate::database::get_db_pool();
        let now = OffsetDateTime::now_utc();
        sqlx::query_as!(
            CurrentUser,
            r#"
                        SELECT
                            u.id            AS "id!: i64",
                            u.email         AS "email!: String",
                            s.session_token AS "session_token!: String",
                            s.expires_at    AS "session_expires_at!: OffsetDateTime"
                        FROM sessions s
                        INNER JOIN users u ON u.id = s.user_id
                        WHERE s.session_token = ? AND s.expires_at > ?
                        "#,
            session_token,
            now,
        )
        .fetch_optional(pool)
        .await
        .ok()?
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub user_id: Option<i64>,
    pub session_token: String,
    pub expires_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagicLink {
    id: OffsetDateTime,
    user_id: i64,
    secret: i64,
    expires_at: OffsetDateTime,
}
