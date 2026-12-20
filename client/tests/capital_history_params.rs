mod common;

use base64ct::{Base64, Encoding};
use bpx_api_client::{
    BpxClient,
    types::capital::{DepositsParams, WithdrawalsParams},
};
use ed25519_dalek::{Signature, SigningKey, Verifier};
use std::collections::BTreeMap;
use wiremock::{
    Mock, MockServer, Request, ResponseTemplate,
    matchers::{method, path},
};

const WITHDRAWALS_PATH: &str = "/wapi/v1/capital/withdrawals";
const DEPOSITS_PATH: &str = "/wapi/v1/capital/deposits";

async fn mock_empty_list(server: &MockServer, route: &str) {
    Mock::given(method("GET"))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_raw("[]", "application/json"))
        .mount(server)
        .await;
}

fn client(server: &MockServer, secret: &str) -> BpxClient {
    BpxClient::builder()
        .base_url(server.uri())
        .secret(secret)
        .build()
        .expect("client should build")
}

async fn only_request(server: &MockServer) -> Request {
    let mut requests = server
        .received_requests()
        .await
        .expect("wiremock should record requests");
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

fn query_pairs(request: &Request) -> BTreeMap<String, String> {
    request
        .url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

/// Rebuilds the string the API verifies (instruction, sorted query, timestamp,
/// window) and checks the request's signature against it, so a filter that is
/// sent but not signed would fail here.
fn assert_signed_over_query(request: &Request, secret: &str, instruction: &str) {
    let header = |name: &str| {
        request
            .headers
            .get(name)
            .unwrap_or_else(|| panic!("missing {name} header"))
            .to_str()
            .unwrap()
            .to_string()
    };
    let mut signee = format!("instruction={instruction}");
    for (k, v) in query_pairs(request) {
        signee.push_str(&format!("&{k}={v}"));
    }
    signee.push_str(&format!(
        "&timestamp={}&window={}",
        header("x-timestamp"),
        header("x-window")
    ));

    let seed: [u8; 32] = Base64::decode_vec(secret).unwrap().try_into().unwrap();
    let verifying_key = SigningKey::from_bytes(&seed).verifying_key();
    let signature_bytes: [u8; 64] = Base64::decode_vec(&header("x-signature"))
        .unwrap()
        .try_into()
        .unwrap();
    verifying_key
        .verify(signee.as_bytes(), &Signature::from_bytes(&signature_bytes))
        .expect("signature should cover every query parameter");
}

#[tokio::test]
async fn withdrawals_can_be_looked_up_by_client_id_and_id() {
    let server = MockServer::start().await;
    mock_empty_list(&server, WITHDRAWALS_PATH).await;
    let secret = common::test_secret();

    let params = WithdrawalsParams::default()
        .with_client_id("payout-42")
        .with_id(7)
        .with_from(1000)
        .with_to(2000)
        .with_limit(50)
        .with_offset(10);
    let withdrawals = client(&server, &secret)
        .get_withdrawals_with(params)
        .await
        .expect("request should succeed");
    assert!(withdrawals.is_empty());

    let request = only_request(&server).await;
    assert_eq!(
        query_pairs(&request),
        BTreeMap::from([
            ("clientId".to_string(), "payout-42".to_string()),
            ("from".to_string(), "1000".to_string()),
            ("id".to_string(), "7".to_string()),
            ("limit".to_string(), "50".to_string()),
            ("offset".to_string(), "10".to_string()),
            ("to".to_string(), "2000".to_string()),
        ])
    );
    assert_signed_over_query(&request, &secret, "withdrawalQueryAll");
}

#[tokio::test]
async fn withdrawals_with_no_filters_send_no_query() {
    let server = MockServer::start().await;
    mock_empty_list(&server, WITHDRAWALS_PATH).await;
    let secret = common::test_secret();

    client(&server, &secret)
        .get_withdrawals_with(WithdrawalsParams::default())
        .await
        .expect("request should succeed");

    let request = only_request(&server).await;
    assert_eq!(request.url.query(), None);
    assert_signed_over_query(&request, &secret, "withdrawalQueryAll");
}

#[tokio::test]
async fn deposits_can_be_filtered_by_time_hash_and_origin() {
    let server = MockServer::start().await;
    mock_empty_list(&server, DEPOSITS_PATH).await;
    let secret = common::test_secret();

    let params = DepositsParams::default()
        .with_from(1000)
        .with_to(2000)
        .with_limit(50)
        .with_offset(10)
        .with_exclude_platform(true)
        .with_transaction_hash("0xabc");
    client(&server, &secret)
        .get_deposits_with(params)
        .await
        .expect("request should succeed");

    let request = only_request(&server).await;
    assert_eq!(
        query_pairs(&request),
        BTreeMap::from([
            ("excludePlatform".to_string(), "true".to_string()),
            ("from".to_string(), "1000".to_string()),
            ("limit".to_string(), "50".to_string()),
            ("offset".to_string(), "10".to_string()),
            ("to".to_string(), "2000".to_string()),
            ("transactionHash".to_string(), "0xabc".to_string()),
        ])
    );
    assert_signed_over_query(&request, &secret, "depositQueryAll");
}

#[tokio::test]
async fn existing_pagination_methods_are_unchanged() {
    let server = MockServer::start().await;
    mock_empty_list(&server, WITHDRAWALS_PATH).await;
    mock_empty_list(&server, DEPOSITS_PATH).await;
    let secret = common::test_secret();
    let client = client(&server, &secret);

    client.get_withdrawals(Some(5), Some(1)).await.unwrap();
    client.get_deposits(Some(5), Some(1)).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.url.query(), Some("limit=5&offset=1"));
    }
}
