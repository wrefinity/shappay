use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;

use crate::errors::app_error::AppError;
use crate::models::audit_log::{AuditLog, AuditStatus};

pub struct AuditRepository;

impl AuditRepository {
    pub async fn log(
        db: &PgPool,
        user_id: Option<Uuid>,
        action: &str,
        resource: &str,
        resource_id: Option<Uuid>,
        payload: Option<&Value>,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
        status: &str,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            INSERT INTO audit_logs (id, user_id, action, resource, resource_id,
                                    payload, ip_address, user_agent, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::audit_status, NOW())
            "#,
            Uuid::new_v4(),
            user_id,
            action,
            resource,
            resource_id,
            payload,
            ip_address,
            user_agent,
            status,
        )
        .execute(db)
        .await?;
        Ok(())
    }
}
