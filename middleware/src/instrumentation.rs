use actix_web::{Error, dev::{Service, ServiceRequest, ServiceResponse, Transform}};
use futures_util::future::{LocalBoxFuture, ready, Ready};
use std::task::{Context, Poll};
use tracing::{Instrument, info_span};

/// Middleware for attaching tracing context (IP, Device, Location) to every request.
pub struct TracingMiddleware;

impl<S, B> Transform<S, ServiceRequest> for TracingMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = TracingService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(TracingService { service }))
    }
}

pub struct TracingService<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for TracingService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Extract IP address
        let ip = req.connection_info().realip_remote_addr().unwrap_or("unknown").to_string();

        // Extract User-Agent (Device)
        let user_agent = req.headers()
            .get("user-agent")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("unknown")
            .to_string();

        // Extract/Simulate Location (GeoIP)
        // In a real app, you'd use a GeoIP library/service here.
        let location = "Simulated Location (GeoIP placeholder)".to_string();

        let method = req.method().to_string();
        let path = req.path().to_string();

        // Create a span with the request metadata
        let span = info_span!(
            "request_action",
            ip = %ip,
            device = %user_agent,
            location = %location,
            method = %method,
            path = %path,
        );

        let fut = self.service.call(req);

        Box::pin(async move {
            fut.instrument(span).await
        })
    }
}
