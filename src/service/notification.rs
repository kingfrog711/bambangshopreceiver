use bambangshop_receiver::{Result, APP_CONFIG, REQWEST_CLIENT, compose_error_response};
use rocket::http::Status;
use crate::model::notification::Notification;
use crate::model::subscriber::SubscriberRequest;
use crate::repository::notification::NotificationRepository;

pub struct NotificationService;

impl NotificationService {
    pub fn receive_notification(payload: Notification) -> Result<Notification> {
        let notification = NotificationRepository::add(payload);
        return Ok(notification);
    }

    pub fn list_messages() -> Result<Vec<String>> {
        return Ok(NotificationRepository::list_all_as_string());
    }

    pub async fn subscribe_request(product_type: &str) -> Result<SubscriberRequest> {
        let publisher_url = format!("{}/notification/subscribe/{}",
            APP_CONFIG.publisher_root_url, product_type.to_uppercase());
        let payload = SubscriberRequest {
            url: format!("{}/receive", APP_CONFIG.get_instance_root_url()),
            name: APP_CONFIG.instance_name.clone(),
        };
        let response = REQWEST_CLIENT
            .post(&publisher_url)
            .json(&payload)
            .send()
            .await;
        return match response {
            Err(e) => Err(compose_error_response(Status::InternalServerError, e.to_string())),
            Ok(r) => {
                let result = r.json::<SubscriberRequest>().await;
                match result {
                    Err(e) => Err(compose_error_response(Status::InternalServerError, e.to_string())),
                    Ok(subscriber) => Ok(subscriber),
                }
            }
        };
    }

    pub async fn unsubscribe_request(product_type: &str) -> Result<SubscriberRequest> {
        let publisher_url = format!("{}/notification/unsubscribe/{}",
            APP_CONFIG.publisher_root_url, product_type.to_uppercase());
        let payload = SubscriberRequest {
            url: format!("{}/receive", APP_CONFIG.get_instance_root_url()),
            name: APP_CONFIG.instance_name.clone(),
        };
        let response = REQWEST_CLIENT
            .delete(&publisher_url)
            .json(&payload)
            .send()
            .await;
        return match response {
            Err(e) => Err(compose_error_response(Status::InternalServerError, e.to_string())),
            Ok(r) => {
                let result = r.json::<SubscriberRequest>().await;
                match result {
                    Err(e) => Err(compose_error_response(Status::InternalServerError, e.to_string())),
                    Ok(subscriber) => Ok(subscriber),
                }
            }
        };
    }
}
