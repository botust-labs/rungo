//! Intasend Payment Gateway

use async_trait::async_trait;
use serde_json::Value;

use crate::distribution::*;
use crate::gateway::{PaymentError, PaymentGateway, PaymentResult};
use crate::subscription::*;
use crate::types::*;

#[derive(Debug, Clone)]
pub struct IntasendConfig {
    pub publishable_key: String,
    pub api_secret: String,
    pub environment: IntasendEnvironment,
}

#[derive(Debug, Clone, Copy)]
pub enum IntasendEnvironment {
    Sandbox,
    Production,
}

impl IntasendConfig {
    pub fn new(publishable_key: impl Into<String>, api_secret: impl Into<String>) -> Self {
        Self {
            publishable_key: publishable_key.into(),
            api_secret: api_secret.into(),
            environment: IntasendEnvironment::Sandbox,
        }
    }
    pub fn production(mut self) -> Self {
        self.environment = IntasendEnvironment::Production;
        self
    }
}

#[derive(Clone)]
pub struct IntasendGateway {
    _config: IntasendConfig,
    _client: reqwest::Client,
}

impl IntasendGateway {
    pub fn new(config: IntasendConfig) -> Self {
        Self {
            _config: config,
            _client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl PaymentGateway for IntasendGateway {
    fn provider(&self) -> PaymentProvider {
        PaymentProvider::Intasend
    }

    async fn create_payment(
        &self,
        amount: Amount,
        customer: Option<Customer>,
        description: Option<String>,
        metadata: Option<Value>,
    ) -> PaymentResult<PaymentIntent> {
        let mut intent = PaymentIntent::new(PaymentProvider::Intasend, amount);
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
            "is_tx_{}",
            uuid::Uuid::new_v4()
        )))
    }
    async fn cancel_payment(&self, _payment_intent_id: &str) -> PaymentResult<TransactionResult> {
        Ok(TransactionResult::failed("Payment cancelled", "cancelled"))
    }
    async fn get_payment(&self, _payment_intent_id: &str) -> PaymentResult<PaymentIntent> {
        Ok(PaymentIntent::new(
            PaymentProvider::Intasend,
            Amount::new(0, "KES"),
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
            Amount::new(100000, "KES"),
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
            &SubscriptionPlan::new("default", Amount::new(100000, "KES"), BillingInterval::Month),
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
            &SubscriptionPlan::new("default", Amount::new(100000, "KES"), BillingInterval::Month),
        ))
    }
    async fn get_subscription(&self, _subscription_id: &str) -> PaymentResult<Subscription> {
        Ok(Subscription::new(
            "plan_123",
            "customer_123",
            &SubscriptionPlan::new("default", Amount::new(100000, "KES"), BillingInterval::Month),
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
            PaymentProvider::Intasend,
            destination,
        );
        payout.description = description;
        Ok(payout)
    }
    async fn get_payout(&self, _payout_id: &str) -> PaymentResult<Payout> {
        Ok(Payout::new(
            Amount::new(1000, "KES"),
            "recipient_123",
            RecipientType::Individual,
            PaymentProvider::Intasend,
            PayoutDestination::Bank {
                account_number: "1234567890".to_string(),
                routing_number: "001".to_string(),
                account_holder_name: "Jane Doe".to_string(),
                bank_name: Some("KCB".to_string()),
            },
        ))
    }
    async fn create_batch_payout(&self, payouts: Vec<Payout>) -> PaymentResult<BatchPayout> {
        Ok(BatchPayout::new(PaymentProvider::Intasend, payouts))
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
            available: Amount::new(1000000, "KES"),
            pending: Amount::new(100000, "KES"),
            currency: "KES".to_string(),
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
            provider: PaymentProvider::Intasend,
            data: value,
            timestamp: chrono::Utc::now(),
        })
    }
}
