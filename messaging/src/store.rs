use crate::models::Notification;
use database::utils::DbId;
use std::sync::Arc;

pub type MessagingResult<T> = Result<T, MessagingError>;

#[derive(Debug, thiserror::Error)]
pub enum MessagingError {
    #[error("Database error: {0}")]
    Database(String),
    #[error("Not found")]
    NotFound,
    #[error("Internal error: {0}")]
    Internal(String),
}

pub trait NotificationStore: Send + Sync {
    fn create(&self, notification: Notification) -> MessagingResult<Notification>;
    fn find_by_user(&self, user_id: &DbId, limit: i64, skip: i64) -> MessagingResult<Vec<Notification>>;
    fn count_unread_by_user(&self, user_id: &DbId) -> MessagingResult<u64>;
    fn mark_as_read(&self, id: &DbId) -> MessagingResult<()>;
    fn mark_all_as_read(&self, user_id: &DbId) -> MessagingResult<()>;
    fn delete(&self, id: &DbId) -> MessagingResult<()>;
}

pub type DynNotificationStore = Arc<dyn NotificationStore>;

pub mod mongo {
    use super::*;
    use mongodb::sync::Collection;
    use mongodb::bson::doc;
    use chrono::Utc;

    pub struct MongoNotificationStore {
        collection: Collection<Notification>,
    }

    impl MongoNotificationStore {
        pub fn new(collection: Collection<Notification>) -> Self {
            Self { collection }
        }
    }

    impl NotificationStore for MongoNotificationStore {
        fn create(&self, mut notification: Notification) -> MessagingResult<Notification> {
            let res = self.collection.insert_one(notification.clone(), None)
                .map_err(|e| MessagingError::Database(e.to_string()))?;
            
            if let Some(id) = res.inserted_id.as_object_id() {
                notification.id = Some(DbId::from_bytes(id.bytes()));
            }
            
            Ok(notification)
        }

        fn find_by_user(&self, user_id: &DbId, limit: i64, skip: i64) -> MessagingResult<Vec<Notification>> {
            let filter = doc! { "userId": user_id.to_string() };
            let options = mongodb::options::FindOptions::builder()
                .sort(doc! { "createdAt": -1 })
                .limit(limit)
                .skip(skip as u64)
                .build();
            
            let cursor = self.collection.find(filter, options)
                .map_err(|e| MessagingError::Database(e.to_string()))?;
            
            let notifications = cursor.filter_map(|r| r.ok()).collect();
            Ok(notifications)
        }

        fn count_unread_by_user(&self, user_id: &DbId) -> MessagingResult<u64> {
            let filter = doc! { 
                "userId": user_id.to_string(),
                "isRead": false
            };
            self.collection.count_documents(filter, None)
                .map_err(|e| MessagingError::Database(e.to_string()))
        }

        fn mark_as_read(&self, id: &DbId) -> MessagingResult<()> {
            let filter = doc! { "_id": id.to_string() };
            let update = doc! {
                "$set": {
                    "isRead": true,
                    "readAt": Utc::now()
                }
            };
            let res = self.collection.update_one(filter, update, None)
                .map_err(|e| MessagingError::Database(e.to_string()))?;
            
            if res.matched_count == 0 {
                return Err(MessagingError::NotFound);
            }
            Ok(())
        }

        fn mark_all_as_read(&self, user_id: &DbId) -> MessagingResult<()> {
            let filter = doc! { "userId": user_id.to_string(), "isRead": false };
            let update = doc! {
                "$set": {
                    "isRead": true,
                    "readAt": Utc::now()
                }
            };
            self.collection.update_many(filter, update, None)
                .map_err(|e| MessagingError::Database(e.to_string()))?;
            Ok(())
        }

        fn delete(&self, id: &DbId) -> MessagingResult<()> {
            let filter = doc! { "_id": id.to_string() };
            self.collection.delete_one(filter, None)
                .map_err(|e| MessagingError::Database(e.to_string()))?;
            Ok(())
        }
    }
}
