use actix_web::{HttpResponse, web};
use utils::response::{ApiResponse, ResponseMeta};
use crate::models::CreateContactRequest;
use crate::models::CreateContactResponse;
use crate::routes::ContactAppState;
use crate::utils::errors::ContactError;
use crate::utils::types::PaginationParams;

/// Handler for submitting a contact request.
pub async fn handle_contact_us(
    state: web::Data<ContactAppState>,
    req:   web::Json<CreateContactRequest>,
) -> Result<HttpResponse, ContactError> {
    let stored_contact = state.contact_service
        .create_contact(req.into_inner())?;
    
    let response_data = CreateContactResponse {
        username:   stored_contact.username.clone(),
        email:      stored_contact.email.clone(),
        message:    stored_contact.message.clone(),
        source:     stored_contact.source.clone(),
    }; 

    Ok(HttpResponse::Created().json(ApiResponse::success_data(
        "Submitted successfully",
        response_data,
    )))
}

/// Handler for listing contact requests.
pub async fn list_contacts(
    state: web::Data<ContactAppState>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse, ContactError> {
    let page  = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(10);

    let (contacts, total) = state.contact_service
        .list_contacts(page, limit)?;

    let response_data: Vec<CreateContactResponse> = contacts
        .iter()
        .map(|contact| {
            CreateContactResponse {
                username:   contact.username.clone(),
                email:      contact.email.clone(),
                message:    contact.message.clone(),
                source:     contact.source.clone(),
            }
        })
        .collect();

    let meta = ResponseMeta::new(page, limit, total);

    Ok(HttpResponse::Ok().json(
        ApiResponse::success_data(
            "Retrieved successfully", 
            response_data
        )
        .with_meta(meta),
    ))
}
