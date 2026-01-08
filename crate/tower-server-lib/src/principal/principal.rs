use std::{future::Future, ops::Deref, pin::Pin};

use actix_web::Error;
use tower_jwt::{Principal, Token};

use crate::{get_bearer_auth_from_header, unauthorized_error};

#[derive(Debug)]
pub struct TowerPrincipal(Principal);

impl Deref for TowerPrincipal {
    type Target = Principal;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl actix_web::FromRequest for TowerPrincipal {
    type Error = Error;

    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(
        req: &actix_web::HttpRequest,
        _payload: &mut actix_web::dev::Payload,
    ) -> Self::Future {
        let auth = get_bearer_auth_from_header(req);

        Box::pin(async move {
            match auth {
                None => Err(unauthorized_error()),
                Some(access_token) => {
                    if access_token.is_empty() {
                        Err(unauthorized_error())
                    } else {
                        match Token(access_token).get_principal() {
                            Ok(p) => Ok(TowerPrincipal(p)),
                            Err(_err) => Err(unauthorized_error()),
                        }
                    }
                }
            }
        })
    }
}
