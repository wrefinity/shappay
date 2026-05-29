use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;

pub struct AuditService;

impl AuditService {
    pub async fn log(
        db: &PgPool,
        user_id: Option<Uuid>,
        action: &str,
        resource: &str,
        resource_id: Option<Uuid>,
        payload: Option<Value>,
        ip: Option<String>,
        ua: Option<String>,
        status: &str,
    ) -> anyhow::Result<()> {
        use crate::repositories::audit_repository::AuditRepository;
        
        AuditRepository::log(
            db,
            user_id,
            action,
            resource,
            resource_id,
            payload.as_ref(),
            ip.as_deref(),
            ua.as_deref(),
            status,
        ).await?;
        
        Ok(())
    }
}
