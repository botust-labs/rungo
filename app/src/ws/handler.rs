use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_ws::AggregatedMessage as Message;
use futures_util::StreamExt;
use crate::state::AppState;
use utils::websocket::{WsMessage, MessageType, ConnectionInfo};
use middleware::jwt::Claims;
use jsonwebtoken::{decode, DecodingKey, Validation};

pub async fn ws_index(
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    // 1. Authenticate (check query param 'token' or Authorization header)
    let token = req.query_string()
        .split('&')
        .find(|s| s.starts_with("token="))
        .and_then(|s| s.strip_prefix("token="))
        .map(|s| s.to_string())
        .or_else(|| {
            req.headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .map(|s| s.to_string())
        });

    let user_id = if let Some(token) = token {
        let decoding_key = DecodingKey::from_secret(state.jwt_secret.as_bytes());
        let mut validation = Validation::default();
        validation.validate_exp = true;
        match decode::<Claims>(&token, &decoding_key, &validation) {
            Ok(data) => Some(data.claims.sub),
            Err(e) => {
                middleware::tracing::warn!("WS Auth Failed: {}", e);
                None
            },
        }
    } else {
        None
    };

    let (res, session, stream) = actix_ws::handle(&req, stream)?;

    let mut stream = stream
        .aggregate_continuations()
        .max_continuation_size(2_usize.pow(20));

    let connection_id = uuid::Uuid::new_v4().to_string();
    let ws_hub = state.ws.hub().clone();

    // Channel for sending messages from hub to this session
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<WsMessage>();

    // Register connection
    let mut info = ConnectionInfo::new(connection_id.clone())
        .with_sender(tx);
    
    if let Some(uid) = user_id {
        info = info.with_user(uid);
    }
    
    ws_hub.register_connection(info);

    // Spawn message handling task
    let conn_id = connection_id.clone();
    let hub = ws_hub.clone();
    
    let mut session_control = session.clone();
    
    actix_rt::spawn(async move {
        loop {
            tokio::select! {
                // Messages FROM the client
                msg = stream.next() => {
                    match msg {
                        Some(Ok(Message::Text(text))) => {
                            middleware::tracing::debug!("WS client {} sent text: {}", conn_id, text);
                            // Process client message (e.g. dynamic subscription)
                            if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                                match ws_msg.msg_type {
                                    MessageType::Ping => {
                                        let _ = session_control.text(serde_json::to_string(&WsMessage::new(MessageType::Pong, "pong")).unwrap()).await;
                                    },
                                    MessageType::Subscribe => {
                                        if let Some(channel) = ws_msg.channel {
                                            hub.subscribe(&conn_id, &channel);
                                        }
                                    },
                                    _ => {}
                                }
                            }
                        }
                        Some(Ok(Message::Binary(_))) => {}
                        Some(Ok(Message::Ping(bytes))) => {
                            let _ = session_control.pong(&bytes).await;
                        }
                        Some(Ok(Message::Close(reason))) => {
                            middleware::tracing::info!("WS client {} closing: {:?}", conn_id, reason);
                            break;
                        }
                        _ => break,
                    }
                }
                // Messages FROM the hub TO the client
                msg = rx.recv() => {
                    if let Some(ws_msg) = msg {
                        if let Ok(json) = serde_json::to_string(&ws_msg) {
                            if session_control.text(json).await.is_err() {
                                break;
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        hub.remove_connection(&conn_id);
    });

    Ok(res)
}
