//! Stripe Payment Gateway

use async_trait::async_trait;
use serde_json::Value;

use crate::distribution::*;
use crate::gateway::{PaymentError, PaymentGateway, PaymentResult};
use crate::subscription::*;
use crate::types::*;

#[derive(Debug, Clone)]
pub struct StripeConfig {
    pub api_key: String,
    pub webhook_secret: String,
    pub environment: StripeEnvironment,
}

#[derive(Debug, Clone, Copy)]
pub enum StripeEnvironment {
    Sandbox,
    Production,
}

impl StripeConfig {
    pub fn new(api_key: impl Into<String>, webhook_secret: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            webhook_secret: webhook_secret.into(),
            environment: StripeEnvironment::Sandbox,
        }
    }
    pub fn production(mut self) -> Self {
        self.environment = StripeEnvironment::Production;
        self
    }
}

#[derive(Clone)]
pub struct StripeGateway {
    _config: StripeConfig,
    _client: reqwest::Client,
}

impl StripeGateway {
    pub fn new(config: StripeConfig) -> Self {
        Self {
            _config: config,
            _client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl PaymentGateway for StripeGateway {
    fn provider(&self) -> PaymentProvider {
        PaymentProvider::Stripe
    }

    async fn create_payment(
        &self,
        amount: Amount,
        customer: Option<Customer>,
        description: Option<String>,
        metadata: Option<Value>,
    ) -> PaymentResult<PaymentIntent> {
        let mut intent = PaymentIntent::new(PaymentProvider::Stripe, amount);
        intent.customer = customer;
        intent.description = description;
        intent.metadata = metadata;
        intent.client_secret = Some(format!("{}_secret_{}", intent.id, uuid::Uuid::new_v4()));
        Ok(intent)
    }

    async fn confirm_payment(
        &self,
        _payment_intent_id: &str,
        _payment_data: Option<Value>,
    ) -> PaymentResult<TransactionResult> {
        Ok(TransactionResult::success(format!(
            "stripe_ch_{}",
            uuid::Uuid::new_v4()
        )))
    }
    async fn cancel_payment(&self, _payment_intent_id: &str) -> PaymentResult<TransactionResult> {
        Ok(TransactionResult::failed("Payment cancelled", "cancelled"))
    }
    async fn get_payment(&self, _payment_intent_id: &str) -> PaymentResult<PaymentIntent> {
        Ok(PaymentIntent::new(
            PaymentProvider::Stripe,
            Amount::new(0, "USD"),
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
            Amount::new(999, "USD"),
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
            &SubscriptionPlan::new("default", Amount::new(999, "USD"), BillingInterval::Month),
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
            &SubscriptionPlan::new("default", Amount::new(999, "USD"), BillingInterval::Month),
        ))
    }
    async fn get_subscription(&self, _subscription_id: &str) -> PaymentResult<Subscription> {
        Ok(Subscription::new(
            "plan_123",
            "customer_123",
            &SubscriptionPlan::new("default", Amount::new(999, "USD"), BillingInterval::Month),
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
            PaymentProvider::Stripe,
            destination,
        );
        payout.description = description;
        Ok(payout)
    }
    async fn get_payout(&self, _payout_id: &str) -> PaymentResult<Payout> {
        Ok(Payout::new(
            Amount::new(1000, "USD"),
            "recipient_123",
            RecipientType::Individual,
            PaymentProvider::Stripe,
            PayoutDestination::Bank {
                account_number: "1234567890".to_string(),
                routing_number: "021000021".to_string(),
                account_holder_name: "John Doe".to_string(),
                bank_name: Some("Stripe Bank".to_string()),
            },
        ))
    }
    async fn create_batch_payout(&self, payouts: Vec<Payout>) -> PaymentResult<BatchPayout> {
        Ok(BatchPayout::new(PaymentProvider::Stripe, payouts))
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
            available: Amount::new(100000, "USD"),
            pending: Amount::new(10000, "USD"),
            currency: "USD".to_string(),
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
            provider: PaymentProvider::Stripe,
            data: value,
            timestamp: chrono::Utc::now(),
        })
    }
}
