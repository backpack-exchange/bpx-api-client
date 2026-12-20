use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{Display, EnumString};

use crate::Blockchain;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Balance {
    pub available: Decimal,
    pub locked: Decimal,
    pub staked: Decimal,
}

impl Balance {
    pub fn total(&self) -> Decimal {
        self.available + self.locked + self.staked
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deposit {
    pub id: i32,
    pub to_address: Option<String>,
    pub from_address: Option<String>,
    pub confirmation_block_number: Option<i32>,
    pub identifier: Option<String>,
    pub transaction_hash: Option<String>,
    pub source: DepositSource,
    pub status: DepositStatus,
    pub subaccount_id: Option<u64>,
    pub symbol: String,
    pub quantity: Decimal,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(
    Debug, Display, Clone, EnumString, PartialEq, Eq, Hash, SerializeDisplay, DeserializeFromStr,
)]
#[strum(serialize_all = "camelCase")]
#[non_exhaustive]
pub enum DepositSource {
    Administrator,
    // Blockchains.
    #[strum(serialize = "0G")]
    ZeroG,
    Aptos,
    Arbitrum,
    Avalanche,
    Base,
    Berachain,
    Bitcoin,
    BitcoinCash,
    Bsc,
    Cardano,
    Dogecoin,
    Eclipse,
    Ethereum,
    Fogo,
    #[strum(serialize = "hyperEVM")]
    HyperEVM,
    Hyperliquid,
    Linea,
    Litecoin,
    Monad,
    Near,
    Polygon,
    Optimism,
    Plasma,
    Robinhood,
    Sei,
    Stable,
    Sui,
    Solana,
    Story,
    Tempo,
    Tron,
    #[strum(serialize = "xRP")]
    XRP,
    Zcash,
    // Payment processors.
    EqualsMoney,
    Banxa,
    Moonpay,
    Onramper,
    // Internal transfer.
    Internal,
    /// A source this client version does not know. Carries the wire string.
    #[strum(default)]
    Unknown(String),
}

#[derive(
    Debug, Display, Clone, EnumString, PartialEq, Eq, Hash, SerializeDisplay, DeserializeFromStr,
)]
#[strum(serialize_all = "camelCase")]
#[non_exhaustive]
pub enum DepositStatus {
    /// Waiting for confirmation, compliance or processing.
    Pending,
    /// Confirmed deposit.
    Confirmed,
    /// Cancelled deposit.
    Cancelled,
    /// Declined payment. Fiat deposits only.
    Declined,
    /// Payment expired. Fiat deposits only.
    Expired,
    /// Payment initiated.
    Initiated,
    /// Payment refunded.
    Refunded,
    /// Ownership verification required.
    OwnershipVerificationRequired,
    /// Sender verification required.
    SenderVerificationRequired,
    /// A status this client version does not know. Carries the wire string.
    #[strum(default)]
    Unknown(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositAddress {
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RequestWithdrawalPayload {
    pub address: String,
    pub blockchain: Blockchain,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    pub quantity: Decimal,
    pub symbol: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_factor_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_lend_redeem: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_borrow: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Withdrawal {
    pub id: i32,
    pub blockchain: Blockchain,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    pub quantity: Decimal,
    pub fee: Decimal,
    pub symbol: String,
    pub status: WithdrawalStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_id: Option<u64>,
    pub to_address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_hash: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(
    Debug, Display, Clone, EnumString, PartialEq, Eq, Hash, SerializeDisplay, DeserializeFromStr,
)]
#[strum(serialize_all = "camelCase")]
#[non_exhaustive]
pub enum WithdrawalStatus {
    /// Waiting for compliance, signing, confirmation or processing.
    Pending,
    /// Confirmed withdrawal.
    Confirmed,
    /// Voided by administrators.
    Void,
    /// Ownership verification required.
    OwnershipVerificationRequired,
    /// A status this client version does not know. Carries the wire string.
    #[strum(default)]
    Unknown(String),
}

/// Filters for the deposit history endpoint (`GET /wapi/v1/capital/deposits`).
///
/// Unset fields are left out of the query string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepositsParams {
    /// From timestamp in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// To timestamp in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    /// Maximum number of results to return. The API defaults to 100, maximum 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// Offset for pagination. The API defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// Exclude platform deposits originating from the exchange.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_platform: Option<bool>,
    /// Filter by transaction hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_hash: Option<String>,
}

impl DepositsParams {
    pub fn with_from(mut self, from: i64) -> Self {
        self.from = Some(from);
        self
    }

    pub fn with_to(mut self, to: i64) -> Self {
        self.to = Some(to);
        self
    }

    pub fn with_limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn with_exclude_platform(mut self, exclude_platform: bool) -> Self {
        self.exclude_platform = Some(exclude_platform);
        self
    }

    pub fn with_transaction_hash<S: Into<String>>(mut self, transaction_hash: S) -> Self {
        self.transaction_hash = Some(transaction_hash.into());
        self
    }
}

/// Filters for the withdrawal history endpoint (`GET /wapi/v1/capital/withdrawals`).
///
/// `client_id` matches the `client_id` sent with [`RequestWithdrawalPayload`], so a
/// caller whose withdrawal request timed out can check whether it was recorded
/// before retrying. Unset fields are left out of the query string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WithdrawalsParams {
    /// Filter by withdrawal ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Filter by client ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// From timestamp in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// To timestamp in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    /// Maximum number of results to return. The API defaults to 100, maximum 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// Offset for pagination. The API defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
}

impl WithdrawalsParams {
    pub fn with_id(mut self, id: i32) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_client_id<S: Into<String>>(mut self, client_id: S) -> Self {
        self.client_id = Some(client_id.into());
        self
    }

    pub fn with_from(mut self, from: i64) -> Self {
        self.from = Some(from);
        self
    }

    pub fn with_to(mut self, to: i64) -> Self {
        self.to = Some(to);
        self
    }

    pub fn with_limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Collateral {
    pub assets_value: Decimal,
    pub borrow_liability: Decimal,
    pub collateral: Vec<CollateralItem>,
    pub imf: Decimal,
    pub unsettled_equity: Decimal,
    pub liabilities_value: Decimal,
    pub margin_fraction: Option<Decimal>,
    pub mmf: Decimal,
    pub net_equity: Decimal,
    pub net_equity_available: Decimal,
    pub net_equity_locked: Decimal,
    pub net_exposure_futures: Decimal,
    pub pnl_unrealized: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollateralItem {
    pub symbol: String,
    pub asset_mark_price: Decimal,
    pub total_quantity: Decimal,
    pub balance_notional: Decimal,
    pub collateral_weight: Decimal,
    pub collateral_value: Decimal,
    pub open_order_quantity: Decimal,
    pub lend_quantity: Decimal,
    pub available_quantity: Decimal,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_wire;

    #[test]
    fn deposit_source_wire() {
        assert_wire(&DepositSource::Administrator, "administrator");
        assert_wire(&DepositSource::ZeroG, "0G");
        assert_wire(&DepositSource::HyperEVM, "hyperEVM");
        assert_wire(&DepositSource::XRP, "xRP");
        assert_wire(&DepositSource::BitcoinCash, "bitcoinCash");
        assert_wire(&DepositSource::EqualsMoney, "equalsMoney");
        assert_wire(&DepositSource::Banxa, "banxa");
        assert_wire(&DepositSource::Moonpay, "moonpay");
        assert_wire(&DepositSource::Onramper, "onramper");
        assert_wire(&DepositSource::Internal, "internal");
        assert_wire(
            &DepositSource::Unknown("someFutureSource".into()),
            "someFutureSource",
        );
    }

    #[test]
    fn deposit_status_wire() {
        assert_wire(&DepositStatus::Confirmed, "confirmed");
        assert_wire(
            &DepositStatus::OwnershipVerificationRequired,
            "ownershipVerificationRequired",
        );
        assert_wire(
            &DepositStatus::SenderVerificationRequired,
            "senderVerificationRequired",
        );
        assert_wire(
            &DepositStatus::Unknown("someFutureStatus".into()),
            "someFutureStatus",
        );
    }

    #[test]
    fn withdrawals_params_use_api_query_keys() {
        let params = WithdrawalsParams::default()
            .with_id(7)
            .with_client_id("payout-42")
            .with_from(1000)
            .with_to(2000)
            .with_limit(50)
            .with_offset(10);
        assert_eq!(
            serde_qs::to_string(&params).unwrap(),
            "id=7&clientId=payout-42&from=1000&to=2000&limit=50&offset=10"
        );
    }

    #[test]
    fn deposits_params_use_api_query_keys() {
        let params = DepositsParams::default()
            .with_from(1000)
            .with_to(2000)
            .with_limit(50)
            .with_offset(10)
            .with_exclude_platform(true)
            .with_transaction_hash("0xabc");
        assert_eq!(
            serde_qs::to_string(&params).unwrap(),
            "from=1000&to=2000&limit=50&offset=10&excludePlatform=true&transactionHash=0xabc"
        );
    }

    #[test]
    fn default_history_params_serialize_to_an_empty_query() {
        assert_eq!(
            serde_qs::to_string(&WithdrawalsParams::default()).unwrap(),
            ""
        );
        assert_eq!(serde_qs::to_string(&DepositsParams::default()).unwrap(), "");
    }

    #[test]
    fn withdrawal_status_wire() {
        assert_wire(&WithdrawalStatus::Void, "void");
        assert_wire(
            &WithdrawalStatus::OwnershipVerificationRequired,
            "ownershipVerificationRequired",
        );
        assert_wire(
            &WithdrawalStatus::Unknown("someFutureStatus".into()),
            "someFutureStatus",
        );
    }
}
