//! Payment Configuration
//!
//! Provides unified configuration for plug-and-play payment providers.

use std::sync::Arc;

use crate::gateway::PaymentGateway;
use crate::providers::{
    IntasendConfig, IntasendGateway, PaystackConfig, PaystackGateway, PesapalConfig, PesapalGateway,
    StripeConfig, StripeGateway,
};
use crate::types::PaymentProvider;

/// Payment configuration for a single provider
#[derive(Debug, Clone)]
pub enum ProviderConfig {
    Stripe(StripeConfig),
    Paystack(PaystackConfig),
    Intasend(IntasendConfig),
    Pesapal(PesapalConfig),
}

impl ProviderConfig {
    pub fn stripe(api_key: impl Into<String>, webhook_secret: impl Into<String>) -> Self {
        Self::Stripe(StripeConfig::new(api_key, webhook_secret))
    }

    pub fn paystack(api_key: impl Into<String>, webhook_secret: impl Into<String>) -> Self {
        Self::Paystack(PaystackConfig::new(api_key, webhook_secret))
    }

    pub fn intasend(publishable_key: impl Into<String>, api_secret: impl Into<String>) -> Self {
        Self::Intasend(IntasendConfig::new(publishable_key, api_secret))
    }

    pub fn pesapal(consumer_key: impl Into<String>, consumer_secret: impl Into<String>) -> Self {
        Self::Pesapal(PesapalConfig::new(consumer_key, consumer_secret))
    }

    pub fn build_gateway(self) -> Arc<dyn PaymentGateway> {
        match self {
            Self::Stripe(config) => {
                let gateway = StripeGateway::new(config);
                Arc::new(gateway) as Arc<dyn PaymentGateway>
            }
            Self::Paystack(config) => {
                let gateway = PaystackGateway::new(config);
                Arc::new(gateway) as Arc<dyn PaymentGateway>
            }
            Self::Intasend(config) => {
                let gateway = IntasendGateway::new(config);
                Arc::new(gateway) as Arc<dyn PaymentGateway>
            }
            Self::Pesapal(config) => {
                let gateway = PesapalGateway::new(config);
                Arc::new(gateway) as Arc<dyn PaymentGateway>
            }
        }
    }
}

/// Main payment configuration
#[derive(Debug, Clone)]
pub struct PaymentConfig {
    pub default_provider: PaymentProvider,
    pub providers: Vec<(PaymentProvider, ProviderConfig)>,
    pub test_mode: bool,
}

impl PaymentConfig {
    pub fn new() -> Self {
        Self {
            default_provider: PaymentProvider::Stripe,
            providers: Vec::new(),
            test_mode: true,
        }
    }

    pub fn with_default(mut self, provider: PaymentProvider) -> Self {
        self.default_provider = provider;
        self
    }

    pub fn add_provider(mut self, config: ProviderConfig) -> Self {
        let provider = match &config {
            ProviderConfig::Stripe(_) => PaymentProvider::Stripe,
            ProviderConfig::Paystack(_) => PaymentProvider::Paystack,
            ProviderConfig::Intasend(_) => PaymentProvider::Intasend,
            ProviderConfig::Pesapal(_) => PaymentProvider::Pesapal,
        };
        self.providers.push((provider, config));
        self
    }

    pub fn test_mode(mut self, enabled: bool) -> Self {
        self.test_mode = enabled;
        self
    }

    pub fn build(&self) -> Arc<dyn PaymentGateway> {
        for (provider, config) in &self.providers {
            if *provider == self.default_provider {
                return config.clone().build_gateway();
            }
        }
        if let Some((_, config)) = self.providers.first() {
            return config.clone().build_gateway();
        }
        ProviderConfig::stripe("default", "default").build_gateway()
    }

    pub fn get_gateway(&self, provider: PaymentProvider) -> Option<Arc<dyn PaymentGateway>> {
        for (p, config) in &self.providers {
            if *p == provider {
                return Some(config.clone().build_gateway());
            }
        }
        None
    }
}

impl Default for PaymentConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl PaymentConfig {
    pub fn from_env() -> Self {
        let mut config = Self::new();
        if let (Ok(key), Ok(secret)) = (
            std::env::var("STRIPE_API_KEY"),
            std::env::var("STRIPE_WEBHOOK_SECRET"),
        ) {
            config = config.add_provider(ProviderConfig::stripe(key, secret));
        }
        if let (Ok(key), Ok(secret)) = (
            std::env::var("PAYSTACK_API_KEY"),
            std::env::var("PAYSTACK_WEBHOOK_SECRET"),
        ) {
            config = config.add_provider(ProviderConfig::paystack(key, secret));
        }
        if let (Ok(pub_key), Ok(secret)) = (
            std::env::var("INTASEND_PUBLISHABLE_KEY"),
            std::env::var("INTASEND_API_SECRET"),
        ) {
            config = config.add_provider(ProviderConfig::intasend(pub_key, secret));
        }
        if let (Ok(key), Ok(secret)) = (
            std::env::var("PESAPAL_CONSUMER_KEY"),
            std::env::var("PESAPAL_CONSUMER_SECRET"),
        ) {
            config = config.add_provider(ProviderConfig::pesapal(key, secret));
        }
        config
    }
}
