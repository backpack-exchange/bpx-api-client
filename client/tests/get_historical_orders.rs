mod common;

use base64ct::{Base64, Encoding};
use bpx_api_client::{
    BpxClient,
    types::{
        history::SortDirection,
        order::{
            OrderHistory, OrderHistoryParams, OrderStatus, OrderType, SelfTradePrevention, Side,
            TimeInForce,
        },
    },
};
use ed25519_dalek::{Signature, Verifier};
use rust_decimal_macros::dec;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn get_historical_orders_signs_and_deserializes_response() {
    let mock_server = MockServer::start().await;
    let response = r#"[
        {
            "id":"123",
            "createdAt":"2026-10-06T01:02:03.456789",
            "executedQuantity":"1.5",
            "executedQuoteQuantity":"150",
            "expiryReason":null,
            "orderType":"Limit",
            "postOnly":true,
            "price":"100",
            "quantity":"2",
            "quoteQuantity":null,
            "selfTradePrevention":"RejectTaker",
            "status":"PartiallyFilled",
            "side":"Bid",
            "stopLossTriggerPrice":null,
            "stopLossLimitPrice":null,
            "stopLossTriggerBy":null,
            "symbol":"SOL_USDC",
            "takeProfitTriggerPrice":null,
            "takeProfitLimitPrice":null,
            "takeProfitTriggerBy":null,
            "timeInForce":"GTC",
            "triggerBy":null,
            "triggerPrice":null,
            "triggerQuantity":null,
            "clientId":42,
            "systemOrderType":null,
            "strategyId":null,
            "slippageTolerance":null,
            "slippageToleranceType":null
        },
        {
            "id":"124",
            "createdAt":"2026-10-06T01:02:04.000000",
            "executedQuantity":null,
            "executedQuoteQuantity":null,
            "expiryReason":null,
            "orderType":"Market",
            "postOnly":null,
            "price":null,
            "quantity":"1",
            "quoteQuantity":null,
            "selfTradePrevention":"RejectMaker",
            "status":"Cancelled",
            "side":"Ask",
            "stopLossTriggerPrice":null,
            "stopLossLimitPrice":null,
            "stopLossTriggerBy":null,
            "symbol":"SOL_USDC_PERP",
            "takeProfitTriggerPrice":null,
            "takeProfitLimitPrice":null,
            "takeProfitTriggerBy":null,
            "timeInForce":"IOC",
            "triggerBy":null,
            "triggerPrice":null,
            "triggerQuantity":null,
            "clientId":null,
            "systemOrderType":null,
            "strategyId":null,
            "slippageTolerance":null,
            "slippageToleranceType":null
        }
    ]"#;

    Mock::given(method("GET"))
        .and(path("/wapi/v1/history/orders"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(response, "application/json"))
        .mount(&mock_server)
        .await;

    let client = BpxClient::builder()
        .base_url(mock_server.uri())
        .secret(common::test_secret())
        .build()
        .expect("client should build");
    let params = OrderHistoryParams::default()
        .with_order_id("123")
        .with_symbol("SOL_USDC")
        .with_market_type("SPOT")
        .with_market_type("PERP")
        .with_asset_class("CRYPTO")
        .with_limit(100)
        .with_offset(0)
        .with_sort_direction(SortDirection::Desc);

    let orders = client
        .get_historical_orders(params)
        .await
        .expect("request should succeed");

    assert_eq!(
        orders,
        vec![
            OrderHistory {
                id: "123".to_string(),
                created_at: chrono::NaiveDateTime::parse_from_str(
                    "2026-10-06T01:02:03.456789",
                    "%Y-%m-%dT%H:%M:%S%.f",
                )
                .expect("valid timestamp"),
                executed_quantity: Some(dec!(1.5)),
                executed_quote_quantity: Some(dec!(150)),
                expiry_reason: None,
                order_type: OrderType::Limit,
                post_only: Some(true),
                price: Some(dec!(100)),
                quantity: Some(dec!(2)),
                quote_quantity: None,
                self_trade_prevention: SelfTradePrevention::RejectTaker,
                status: OrderStatus::PartiallyFilled,
                side: Side::Bid,
                stop_loss_trigger_price: None,
                stop_loss_limit_price: None,
                stop_loss_trigger_by: None,
                symbol: "SOL_USDC".to_string(),
                take_profit_trigger_price: None,
                take_profit_limit_price: None,
                take_profit_trigger_by: None,
                time_in_force: TimeInForce::GTC,
                trigger_by: None,
                trigger_price: None,
                trigger_quantity: None,
                client_id: Some(42),
                system_order_type: None,
                strategy_id: None,
                slippage_tolerance: None,
                slippage_tolerance_type: None,
            },
            OrderHistory {
                id: "124".to_string(),
                created_at: chrono::NaiveDateTime::parse_from_str(
                    "2026-10-06T01:02:04.000000",
                    "%Y-%m-%dT%H:%M:%S%.f",
                )
                .expect("valid timestamp"),
                executed_quantity: None,
                executed_quote_quantity: None,
                expiry_reason: None,
                order_type: OrderType::Market,
                post_only: None,
                price: None,
                quantity: Some(dec!(1)),
                quote_quantity: None,
                self_trade_prevention: SelfTradePrevention::RejectMaker,
                status: OrderStatus::Cancelled,
                side: Side::Ask,
                stop_loss_trigger_price: None,
                stop_loss_limit_price: None,
                stop_loss_trigger_by: None,
                symbol: "SOL_USDC_PERP".to_string(),
                take_profit_trigger_price: None,
                take_profit_limit_price: None,
                take_profit_trigger_by: None,
                time_in_force: TimeInForce::IOC,
                trigger_by: None,
                trigger_price: None,
                trigger_quantity: None,
                client_id: None,
                system_order_type: None,
                strategy_id: None,
                slippage_tolerance: None,
                slippage_tolerance_type: None,
            },
        ]
    );

    let requests = mock_server
        .received_requests()
        .await
        .expect("wiremock should record requests");
    assert_eq!(requests.len(), 1);
    let request = &requests[0];

    let pairs: Vec<_> = request
        .url
        .query()
        .expect("order history request should include query parameters")
        .split('&')
        .map(|segment| segment.split_once('=').expect("bare query key"))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("orderId", "123"),
            ("symbol", "SOL_USDC"),
            ("limit", "100"),
            ("offset", "0"),
            ("marketType", "SPOT"),
            ("marketType", "PERP"),
            ("assetClass", "CRYPTO"),
            ("sortDirection", "Desc"),
        ]
    );

    let timestamp = request
        .headers
        .get("x-timestamp")
        .expect("x-timestamp header should be present")
        .to_str()
        .expect("x-timestamp header should be valid ASCII");
    let window = request
        .headers
        .get("x-window")
        .expect("x-window header should be present")
        .to_str()
        .expect("x-window header should be valid ASCII");
    let signature_b64 = request
        .headers
        .get("x-signature")
        .expect("x-signature header should be present")
        .to_str()
        .expect("x-signature header should be valid ASCII");
    let signature_bytes = Base64::decode_vec(signature_b64).expect("valid base64 signature");
    let signature = Signature::from_slice(&signature_bytes).expect("valid ed25519 signature");

    let expected_signee = format!(
        "instruction=orderHistoryQueryAll&assetClass=CRYPTO&limit=100&marketType=SPOT&marketType=PERP&offset=0&orderId=123&sortDirection=Desc&symbol=SOL_USDC&timestamp={timestamp}&window={window}"
    );
    client
        .verifying_key()
        .expect("client should have verifying key")
        .verify(expected_signee.as_bytes(), &signature)
        .expect("signature should verify over orderHistoryQueryAll and query parameters");
}
