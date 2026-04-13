use chrono::{DateTime, Utc, TimeZone};
use mongodb::bson;
use serde::{Deserialize, Deserializer, Serialize, Serializer, self};

/// Serialize chrono::DateTime<Utc> as BSON Date
pub fn serialize<S>(date: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let bson_dt = bson::DateTime::from_millis(date.timestamp_millis());
    bson_dt.serialize(serializer)
}

/// Deserialize BSON Date as chrono::DateTime<Utc>
/// Supports both BSON DateTime and ISO String formats for robustness
pub fn deserialize<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;
    let bson_val = bson::Bson::deserialize(deserializer)?;
    match bson_val {
        bson::Bson::DateTime(dt) => {
            // Handle potential out-of-range timestamps safely
            let millis = dt.timestamp_millis();
            Utc.timestamp_millis_opt(millis)
                .single()
                .ok_or_else(|| D::Error::custom(format!("Timestamp out of range: {}", millis)))
        }
        bson::Bson::String(s) => {
            s.parse::<DateTime<Utc>>()
                .map_err(|e| D::Error::custom(format!("Failed to parse date string: {}", e)))
        }
        _ => Err(D::Error::custom("Expected BSON DateTime or ISO String")),
    }
}

/// Helpers for Option<DateTime<Utc>>
pub mod option {
    use super::*;

    pub fn serialize<S>(date: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match date {
            Some(dt) => {
                let bson_dt = bson::DateTime::from_millis(dt.timestamp_millis());
                serializer.serialize_some(&bson_dt)
            }
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::Error;
        let bson_val = bson::Bson::deserialize(deserializer)?;
        match bson_val {
            bson::Bson::DateTime(dt) => {
                let millis = dt.timestamp_millis();
                Utc.timestamp_millis_opt(millis)
                    .single()
                    .ok_or_else(|| D::Error::custom(format!("Timestamp out of range: {}", millis)))
                    .map(Some)
            }
            bson::Bson::String(s) if s.is_empty() => Ok(None),
            bson::Bson::String(s) => {
                s.parse::<DateTime<Utc>>()
                    .map(Some)
                    .map_err(|e| D::Error::custom(format!("Failed to parse date string: {}", e)))
            }
            bson::Bson::Null => Ok(None),
            _ => Ok(None), // Fallback for other types to avoid crashing the whole list
        }
    }
}
