use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;
use crate::models::notification::{NotificationType, NotificationChannel};

pub struct NotificationService;

impl NotificationService {
    pub async fn send(
        db: &PgPool,
        user_id: Uuid,
        notif_type: NotificationType,
        channel: NotificationChannel,
        title: &str,
        body: &str,
        metadata: Option<Value>,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO notifications (id, user_id, notification_type, channel, title, body, metadata, created_at)
            VALUES ($1, $2, $3::notification_type, $4::notification_channel, $5, $6, $7, NOW())
            "#,
            Uuid::new_v4(),
            user_id,
            notif_type as NotificationType,
            channel as NotificationChannel,
            title,
            body,
            metadata,
        )
        .execute(db)
        .await?;
        
        // In production, this would also trigger FCM/APNS or Email/SMS
        
        Ok(())
    }
}
