use bpx_api_types::fill::{Fill, FillsHistoryParams};
use bpx_api_types::order::{OrderHistory, OrderHistoryParams};

use crate::BpxClient;
use crate::error::{Error, Result};

#[doc(hidden)]
pub const API_FILLS_HISTORY: &str = "/wapi/v1/history/fills";
#[doc(hidden)]
pub const API_ORDERS_HISTORY: &str = "/wapi/v1/history/orders";

impl BpxClient {
    /// Fetches historical fills with optional filtering and pagination parameters.
    pub async fn get_historical_fills(&self, params: FillsHistoryParams) -> Result<Vec<Fill>> {
        let query_string = serde_qs::to_string(&params)
            .map_err(|e| Error::UrlParseError(e.to_string().into_boxed_str()))?;
        let mut url = self.base_url.join(API_FILLS_HISTORY)?;
        url.set_query(Some(&query_string));
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }

    /// Fetches order history with optional filtering and pagination parameters.
    pub async fn get_historical_orders(
        &self,
        params: OrderHistoryParams,
    ) -> Result<Vec<OrderHistory>> {
        let query_string = serde_qs::Config::new()
            .array_format(serde_qs::ArrayFormat::Unindexed)
            .serialize_string(&params)
            .map_err(|e| Error::UrlParseError(e.to_string().into_boxed_str()))?;
        let mut url = self.base_url.join(API_ORDERS_HISTORY)?;
        if !query_string.is_empty() {
            url.set_query(Some(&query_string));
        }
        let res = self.get(url).await?;
        Self::deserialize_json(res).await
    }
}
