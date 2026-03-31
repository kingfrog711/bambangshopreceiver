use rocket::serde::json::Json;

use bambangshop_receiver::Result;
use crate::model::notification::Notification;
use crate::model::subscriber::SubscriberRequest;
use crate::service::notification::NotificationService;

#[get("/")]
pub fn list() -> Result<Json<Vec<String>>> {
    return match NotificationService::list_messages() {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e),
    };
}

#[post("/receive", data = "<payload>")]
pub fn receive(payload: Json<Notification>) -> Result<Json<Notification>> {
    return match NotificationService::receive_notification(payload.into_inner()) {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e),
    };
}

#[post("/subscribe/<product_type>")]
pub async fn subscribe(product_type: &str) -> Result<Json<SubscriberRequest>> {
    return match NotificationService::subscribe_request(product_type).await {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e),
    };
}

#[delete("/unsubscribe/<product_type>")]
pub async fn unsubscribe(product_type: &str) -> Result<Json<SubscriberRequest>> {
    return match NotificationService::unsubscribe_request(product_type).await {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e),
    };
}
