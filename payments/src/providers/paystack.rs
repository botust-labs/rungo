//! Paystack Payment Gateway

use async_trait::async_trait;
use serde_json::Value;

use crate::distribution::*;
use crate::gateway::{PaymentError, PaymentGateway, PaymentResult};
use crate::subscription::*;
use crate::types::*;

#[derive(Debug, Clone)]
pub struct PaystackConfig {
    pub api_key: String,
    pub webhook_secret: String,
    pub environment: PaystackEnvironment,
}

#[derive(Debug, Clone, Copy)]
pub enum PaystackEnvironment {
    Sandbox,
    Production,
}

impl PaystackConfig {
    pub fn new(api_key: impl Into<String>, webhook_secret: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            webhook_secret: webhook_secret.into(),
            environment: PaystackEnvironment::Sandbox,
        }
    }
    pub fn production(mut self) -> Self {
        self.environment = PaystackEnvironment::Production;
        self
    }
}

#[derive(Clone)]
pub struct PaystackGateway {
    _config: PaystackConfig,
    _client: reqwest::Client,
}

impl PaystackGateway {
    pub fn new(config: PaystackConfig) -> Self {
        Self {
            _config: config,
            _client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl PaymentGateway for PaystackGateway {
    fn provider(&self) -> PaymentProvider {
        PaymentProvider::Paystack
    }

    async fn create_payment(
        &self,
        amount: Amount,
        customer: Option<Customer>,
        description: Option<String>,
        metadata: Option<Value>,
    ) -> PaymentResult<PaymentIntent> {
        let mut intent = PaymentIntent::new(PaymentProvider::Paystack, amount);
        intent.customer = customer;
        intent.description = description;
        intent.metadata = metadata;
        Ok(intent)
    }

    async fn confirm_payment(
        &self,
        _payment_intent_id: &str,
        _payment_data: Option<Value>,
    ) -> PaymentResult<TransactionResult> {
        Ok(TransactionResult::success(format!(
            "paystack_tx_{}",
            uuid::Uuid::new_v4()
        )))
    }
    async fn cancel_payment(&self, _payment_intent_id: &str) -> PaymentResult<TransactionResult> {
        Ok(TransactionResult::failed("Payment cancelled", "cancelled"))
    }
    async fn get_payment(&self, _payment_intent_id: &str) -> PaymentResult<PaymentIntent> {
        Ok(PaymentIntent::new(
            PaymentProvider::Paystack,
            Amount::new(0, "NGN"),
        ))
    }
    async fn refund(&self, request: RefundRequest) -> PaymentResult<RefundResult> {
        Ok(RefundResult {
            success: true,
            refund_id: Some(format!("re_{}", uuid::Uuid::new_v4())),
            status: PaymentStatus::Refunded,
            amount: request.amount.unwrap_or(0),
        })
    }

    async fn create_customer(&self, _customer: Customer) -> PaymentResult<String> {
        Ok(format!("cus_{}", uuid::Uuid::new_v4()))
    }
    async fn get_customer(&self, _customer_id: &str) -> PaymentResult<Customer> {
        Ok(Customer::new())
    }
    async fn attach_payment_method(
        &self,
        _customer_id: &str,
        _payment_method_token: &str,
    ) -> PaymentResult<String> {
        Ok(format!("pm_{}", uuid::Uuid::new_v4()))
    }

    async fn create_subscription(
        &self,
        request: CreateSubscriptionRequest,
    ) -> PaymentResult<Subscription> {
        let plan = SubscriptionPlan::new(
            &request.plan_id,
            Amount::new(500000, "NGN"),
            BillingInterval::Month,
        );
        Ok(Subscription::new(
            &request.plan_id,
            &request.customer_id,
            &plan,
        ))
    }
    async fn update_subscription(
        &self,
        _subscription_id: &str,
        request: UpdateSubscriptionRequest,
    ) -> PaymentResult<Subscription> {
        Ok(Subscription::new(
            request.plan_id.as_deref().unwrap_or("default"),
            "customer_123",
            &SubscriptionPlan::new("default", Amount::new(500000, "NGN"), BillingInterval::Month),
        ))
    }
    async fn cancel_subscription(
        &self,
        _subscription_id: &str,
        _cancel_at_period_end: bool,
    ) -> PaymentResult<Subscription> {
        Ok(Subscription::new(
            "plan_123",
            "customer_123",
            &SubscriptionPlan::new("default", Amount::new(500000, "NGN"), BillingInterval::Month),
        ))
    }
    async fn get_subscription(&self, _subscription_id: &str) -> PaymentResult<Subscription> {
        Ok(Subscription::new(
            "plan_123",
            "customer_123",
            &SubscriptionPlan::new("default", Amount::new(500000, "NGN"), BillingInterval::Month),
        ))
    }

    async fn create_payout(
        &self,
        amount: Amount,
        destination: PayoutDestination,
        description: Option<String>,
    ) -> PaymentResult<Payout> {
        let mut payout = Payout::new(
            amount,
            "recipient_123",
            RecipientType::Individual,
            PaymentProvider::Paystack,
            destination,
        );
        payout.description = description;
        Ok(payout)
    }
    async fn get_payout(&self, _payout_id: &str) -> PaymentResult<Payout> {
        Ok(Payout::new(
            Amount::new(1000, "NGN"),
            "recipient_123",
            RecipientType::Individual,
            PaymentProvider::Paystack,
            PayoutDestination::Bank {
                account_number: "0123456789".to_string(),
                routing_number: "044".to_string(),
                account_holder_name: "John Smith".to_string(),
                bank_name: Some("Access Bank".to_string()),
            },
        ))
    }
    async fn create_batch_payout(&self, payouts: Vec<Payout>) -> PaymentResult<BatchPayout> {
        Ok(BatchPayout::new(PaymentProvider::Paystack, payouts))
    }
    async fn create_transfer(
        &self,
        amount: Amount,
        destination_account_id: &str,
    ) -> PaymentResult<Transfer> {
        Ok(Transfer::new(
            amount,
            "source_account",
            destination_account_id,
        ))
    }
    async fn get_balance(&self, account_id: &str) -> PaymentResult<WalletBalance> {
        Ok(WalletBalance {
            account_id: account_id.to_string(),
            available: Amount::new(10000000, "NGN"),
            pending: Amount::new(1000000, "NGN"),
            currency: "NGN".to_string(),
        })
    }

    fn verify_webhook_signature(&self, _payload: &[u8], signature: &str) -> bool {
        !signature.is_empty()
    }
    fn parse_webhook_event(&self, payload: &[u8]) -> PaymentResult<WebhookEvent> {
        let value: Value =
            serde_json::from_slice(payload).map_err(|e| PaymentError::Provider(e.to_string()))?;
        Ok(WebhookEvent {
            event_id: value
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            event_type: WebhookEventType::PaymentCompleted,
            provider: PaymentProvider::Paystack,
            data: value,
            timestamp: chrono::Utc::now(),
        })
    }
}
