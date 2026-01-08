use std::collections::HashMap;

use paste::paste;
use reqwest::header::HeaderValue;
use reqwest::header::CONTENT_TYPE;
use reqwest::{Client, Error, Response};
use serde::Serialize;
use tower_common::bincode_decode;
use tower_common::bincode_encode;

macro_rules! bin_http {
    ($method:ident) => {
        paste! {
            ///for bin param
            pub async fn [<$method _bin>]<T>(
                url: &str,
                req: T,
                token: Option<String>,
            ) -> Result<Response, Error> where T:Serialize {
                let req = bincode_encode(&req);
                Client::new()
                    .$method(url.to_owned())
                    .bearer_auth(&token.unwrap_or_default())
                    .body(req)
                    .send()
                    .await
            }
            ///for text param (which is bin serialized )
            pub async fn [<$method _bin_text>](
                url: &str,
                req: String,
                token: Option<String>,
            ) -> Result<Response, Error> {
                Client::new()
                    .$method(url.to_owned())
                    .bearer_auth(&token.unwrap_or_default())
                    .body(req)
                    .send()
                    .await
            }
            ///for text param (which is json serialized )
            pub async fn [<$method _text>](
                url: &str,
                req: String,
                token: Option<String>,
            ) -> Result<Response, Error> {
                Client::new()
                    .$method(url.to_owned())
                    .bearer_auth(&token.unwrap_or_default())
                    .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
                    .body(req)
                    .send()
                    .await
            }
            ///for json param
            pub async fn $method<T>(
                url: &str,
                req: T,
                token: Option<String>,
            ) -> Result<Response, Error> where T:Serialize {
                Client::new()
                    .$method(url.to_owned())
                    .bearer_auth(&token.unwrap_or_default())
                    .json(&req)
                    .send()
                    .await
            }
        }
    };
}
// fb_http!(get);
bin_http!(post);
bin_http!(put);
bin_http!(delete);

///.query(&[("foo", "a"), ("foo", "b")])
/// or
/// .query(&hashmap)
pub async fn get<T>(url: &str, req: T, token: Option<String>) -> Result<Response, Error>
where
    T: Serialize,
{
    Client::new()
        .get(url.to_owned())
        .bearer_auth(&token.unwrap_or_default())
        .query(&req)
        .send()
        .await
}
