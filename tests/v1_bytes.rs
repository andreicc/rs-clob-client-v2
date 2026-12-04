#![cfg(feature = "clob")]
#![allow(clippy::unwrap_used, reason = "test")]
//! A V1 MARKET SIGNS BYTE FOR BYTE AS BEFORE EXCHANGE V3 SUPPORT (polygod, 2026-12-04).
//!
//! The same limit order on a CTF token (a "v1" market, plain and neg-risk) is built through
//! `limit_order().token_id(..)` with a fixed salt, its timestamp fixed, signed for POLY_1271 on
//! Polygon mainnet, and serialized as the venue receives it. The expected bodies were produced by
//! fork rev 6d11d59 (before the Exchange V3 cherry-pick) and must not change.

mod common;

use std::str::FromStr as _;

use alloy::primitives::{U256, address};
use alloy::signers::Signer as _;
use alloy::signers::local::LocalSigner;
use httpmock::MockServer;
use polymarket_client_sdk_v2::POLYGON;
use polymarket_client_sdk_v2::auth::Credentials;
use polymarket_client_sdk_v2::clob::types::{
    OrderPayload, OrderType, Side, SignableOrder, SignatureType,
};
use polymarket_client_sdk_v2::clob::{Client, Config};
use polymarket_client_sdk_v2::types::Decimal;
use reqwest::StatusCode;
use rust_decimal_macros::dec;
use serde_json::json;

use crate::common::{API_KEY, PASSPHRASE, PRIVATE_KEY, SECRET};

async fn signed_body(neg_risk: bool) -> anyhow::Result<String> {
    let server = MockServer::start();
    let signer = LocalSigner::from_str(PRIVATE_KEY)?.with_chain_id(Some(POLYGON));
    let token = U256::from_str(
        "109739233342766740405629398653245205853661167967417372081089840996781950427259",
    )?;
    server.mock(|when, then| {
        when.method(httpmock::Method::GET).path("/version");
        then.status(StatusCode::OK)
            .json_body(json!({ "version": 2 }));
    });
    server.mock(|when, then| {
        when.method(httpmock::Method::GET).path("/neg-risk");
        then.status(StatusCode::OK)
            .json_body(json!({ "neg_risk": neg_risk }));
    });
    server.mock(|when, then| {
        when.method(httpmock::Method::GET).path("/tick-size");
        then.status(StatusCode::OK)
            .json_body(json!({ "minimum_tick_size": 0.01 }));
    });
    let client = Client::new(&server.base_url(), Config::default())?
        .authentication_builder(&signer)
        .credentials(Credentials::new(
            API_KEY,
            SECRET.to_owned(),
            PASSPHRASE.to_owned(),
        ))
        .funder(address!("0x1111111111111111111111111111111111111111"))
        .signature_type(SignatureType::Poly1271)
        .salt_generator(|| 479_249_096_354)
        .authenticate()
        .await?;
    let built = client
        .limit_order()
        .token_id(token)
        .price(dec!(0.99))
        .size(Decimal::from(403))
        .side(Side::Buy)
        .build()
        .await?;
    let OrderPayload::V2(payload) = built.payload else {
        panic!("a v1 market's order is a V2 payload");
    };
    let mut order = payload.order;
    order.timestamp = U256::from(1_796_321_373_686_u64);
    let signable = SignableOrder::builder()
        .payload(OrderPayload::new(order, payload.expiration))
        .order_type(OrderType::GTC)
        .build();
    let signed = client.sign(&signer, signable).await?;
    Ok(serde_json::to_string(&signed)?)
}

#[tokio::test]
async fn a_v1_market_order_signs_byte_for_byte_as_before() -> anyhow::Result<()> {
    let plain = signed_body(false).await?;
    let neg_risk = signed_body(true).await?;
    assert_eq!(plain, EXPECTED_PLAIN);
    assert_eq!(neg_risk, EXPECTED_NEG_RISK);
    Ok(())
}

const EXPECTED_PLAIN: &str = r#"{"order":{"salt":479249096354,"maker":"0x1111111111111111111111111111111111111111","signer":"0x1111111111111111111111111111111111111111","tokenId":"109739233342766740405629398653245205853661167967417372081089840996781950427259","makerAmount":"398970000","takerAmount":"403000000","side":"BUY","expiration":"0","signatureType":3,"timestamp":"1796321373686","metadata":"0x0000000000000000000000000000000000000000000000000000000000000000","builder":"0x0000000000000000000000000000000000000000000000000000000000000000","signature":"0x06b68656c3b8ea9208dcd1818822a5926c87549bdb0effc4f840314d1cfecd8e44e5a05eecde92494cbf0d2df2d733558446c4c1568f5d5ea544b95e3e0307341b3264e159346253e26a64e00b69032db0e7d32f94628de3e6eecb50304d7af3d281532a22739a561242bafbf596d9fca6759b09049f2852b1ecd0e69f4ac0d3944f726465722875696e743235362073616c742c61646472657373206d616b65722c61646472657373207369676e65722c75696e7432353620746f6b656e49642c75696e74323536206d616b6572416d6f756e742c75696e743235362074616b6572416d6f756e742c75696e743820736964652c75696e7438207369676e6174757265547970652c75696e743235362074696d657374616d702c62797465733332206d657461646174612c62797465733332206275696c6465722900ba"},"orderType":"GTC","owner":"00000000-0000-0000-0000-000000000000"}"#;
const EXPECTED_NEG_RISK: &str = r#"{"order":{"salt":479249096354,"maker":"0x1111111111111111111111111111111111111111","signer":"0x1111111111111111111111111111111111111111","tokenId":"109739233342766740405629398653245205853661167967417372081089840996781950427259","makerAmount":"398970000","takerAmount":"403000000","side":"BUY","expiration":"0","signatureType":3,"timestamp":"1796321373686","metadata":"0x0000000000000000000000000000000000000000000000000000000000000000","builder":"0x0000000000000000000000000000000000000000000000000000000000000000","signature":"0x20724cc2d643cae9a9d9026bca3a7fd9b93614f69da552f534840f2921a27e914db579d2c67e83af270f4a4109c77d2478e15cefeb463c5a7e39f0abbf5fe1021b9b858f53327b0bd13af8ec14cfb35234fb9eb7b0504d1a4e61f433840d30e81a81532a22739a561242bafbf596d9fca6759b09049f2852b1ecd0e69f4ac0d3944f726465722875696e743235362073616c742c61646472657373206d616b65722c61646472657373207369676e65722c75696e7432353620746f6b656e49642c75696e74323536206d616b6572416d6f756e742c75696e743235362074616b6572416d6f756e742c75696e743820736964652c75696e7438207369676e6174757265547970652c75696e743235362074696d657374616d702c62797465733332206d657461646174612c62797465733332206275696c6465722900ba"},"orderType":"GTC","owner":"00000000-0000-0000-0000-000000000000"}"#;
