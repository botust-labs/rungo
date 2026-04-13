use std::sync::Arc;
use crate::models::{Notification, NotificationType};
use crate::store::NotificationStore;
use database::utils::DbId;
use utils::websocket::{WsService, Notification as WsNotification};

pub struct MessagingService {
    store: Arc<dyn NotificationStore>,
    ws: Arc<WsService>,
}

impl MessagingService {
    pub fn new(store: Arc<dyn NotificationStore>, ws: Arc<WsService>) -> Self {
        Self { store, ws }
    }

    pub fn notify_user(
        &self, 
        user_id: DbId, 
        title: impl Into<String>, 
        message: impl Into<String>, 
        n_type: NotificationType,
        link: Option<String>,
        payload: Option<serde_json::Value>
    ) -> Result<(), crate::store::MessagingError> {
        let mut notification = Notification::new(user_id.clone(), title, message, n_type);
        notification.link = link;
        notification.payload = payload;

        // 1. Persist to DB
        let saved = self.store.create(notification)?;

        // 2. Push via WebSocket if user is online
        let ws_notif = WsNotification::new(&saved.title, &saved.message)
            .with_data(serde_json::json!({
                "id": saved.id,
                "type": saved.notification_type,
                "createdAt": saved.created_at,
                "link": saved.link,
                "payload": saved.payload,
            }));
        
        self.ws.notify_user(&user_id.to_string(), ws_notif);

        Ok(())
    }

    pub fn mark_as_read(&self, id: &DbId) -> Result<(), crate::store::MessagingError> {
        self.store.mark_as_read(id)
    }

    pub fn mark_all_as_read(&self, user_id: &DbId) -> Result<(), crate::store::MessagingError> {
        self.store.mark_all_as_read(user_id)
    }

    pub fn get_user_notifications(&self, user_id: &DbId, limit: i64, skip: i64) -> Result<Vec<Notification>, crate::store::MessagingError> {
        self.store.find_by_user(user_id, limit, skip)
    }

    pub fn get_unread_count(&self, user_id: &DbId) -> Result<u64, crate::store::MessagingError> {
        self.store.count_unread_by_user(user_id)
    }
}
