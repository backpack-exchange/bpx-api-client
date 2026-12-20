use crate::error::{Error, Result};
use std::collections::HashMap;

use bpx_api_types::{
    Blockchain,
    capital::{
        Balance, Collateral, Deposit, DepositAddress, DepositsParams, RequestWithdrawalPayload,
        Withdrawal, WithdrawalsParams,
    },
};

use crate::BpxClient;

#[doc(hidden)]
pub const API_CAPITAL: &str = "/api/v1/capital";
#[doc(hidden)]
pub const API_DEPOSITS: &str = "/wapi/v1/capital/deposits";
#[doc(hidden)]
pub const API_DEPOSIT_ADDRESS: &str = "/wapi/v1/capital/deposit/address";
#[doc(hidden)]
pub const API_WITHDRAWALS: &str = "/wapi/v1/capital/withdrawals";
#[doc(hidden)]
pub const API_COLLATERAL: &str = "/api/v1/capital/collateral";

impl BpxClient {
    /// Fetches the account's current balances.
    pub async fn get_balances(&self) -> Result<HashMap<String, Balance>> {
        let url = self.base_url.join(API_CAPITAL)?;
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Retrieves a list of deposits with optional pagination.
    ///
    /// Use [`BpxClient::get_deposits_with`] to filter by time, transaction hash
    /// or platform origin.
    pub async fn get_deposits(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Deposit>> {
        let mut url = self.base_url.join(API_DEPOSITS)?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(limit) = limit {
                query.append_pair("limit", &limit.to_string());
            }
            if let Some(offset) = offset {
                query.append_pair("offset", &offset.to_string());
            }
        }
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Retrieves deposits matching the given filters.
    pub async fn get_deposits_with(&self, params: DepositsParams) -> Result<Vec<Deposit>> {
        let mut url = self.base_url.join(API_DEPOSITS)?;
        let query = serde_qs::to_string(&params)
            .map_err(|e| Error::UrlParseError(e.to_string().into_boxed_str()))?;
        if !query.is_empty() {
            url.set_query(Some(&query));
        }
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Fetches the deposit address for a specified blockchain.
    pub async fn get_deposit_address(&self, blockchain: Blockchain) -> Result<DepositAddress> {
        let mut url = self.base_url.join(API_DEPOSIT_ADDRESS)?;
        url.query_pairs_mut()
            .append_pair("blockchain", &blockchain.to_string());
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Retrieves a list of withdrawals with optional pagination.
    ///
    /// Use [`BpxClient::get_withdrawals_with`] to look up a withdrawal by ID or
    /// client ID, or to filter by time.
    pub async fn get_withdrawals(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Withdrawal>> {
        let mut url = self.base_url.join(API_WITHDRAWALS)?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(limit) = limit {
                query.append_pair("limit", &limit.to_string());
            }
            if let Some(offset) = offset {
                query.append_pair("offset", &offset.to_string());
            }
        }
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Retrieves withdrawals matching the given filters.
    ///
    /// Filtering by `client_id` finds a withdrawal submitted with the same
    /// `client_id` in [`RequestWithdrawalPayload`], for example to check whether a
    /// request that timed out was recorded before sending it again.
    pub async fn get_withdrawals_with(&self, params: WithdrawalsParams) -> Result<Vec<Withdrawal>> {
        let mut url = self.base_url.join(API_WITHDRAWALS)?;
        let query = serde_qs::to_string(&params)
            .map_err(|e| Error::UrlParseError(e.to_string().into_boxed_str()))?;
        if !query.is_empty() {
            url.set_query(Some(&query));
        }
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Submits a withdrawal request for the specified payload.
    pub async fn request_withdrawal(
        &self,
        payload: RequestWithdrawalPayload,
    ) -> Result<Withdrawal> {
        let endpoint = self.base_url.join(API_WITHDRAWALS)?;
        let res = self.post(endpoint, payload).await?;
        Self::deserialize_json(res).await
    }

    /// Fetches the subaccount's collateral information.
    pub async fn get_collateral(&self) -> Result<Collateral> {
        let url = self.base_url.join(API_COLLATERAL)?;
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }
}
