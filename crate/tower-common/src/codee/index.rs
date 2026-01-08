use codee::{binary::BincodeSerdeCodec, Decoder, Encoder};
use serde::{de::DeserializeOwned, Serialize};
use tracing::error;

use super::TowerBase64;
use crate::ApiError;

pub fn str_to_filename(param: &str) -> String {
    let str = bincode_encode(param);
    str.replace("/", "")
}

pub fn bincode_encode<T: Serialize>(param: T) -> String {
    TowerBase64::<BincodeSerdeCodec>::encode(&param).unwrap()
}

pub fn bincode_decode<T: DeserializeOwned>(param: &str) -> T {
    bincode_dec(param).unwrap()
}

pub fn bincode_dec<T: DeserializeOwned>(param: &str) -> Result<T, ApiError> {
    TowerBase64::<BincodeSerdeCodec>::decode(param).map_err(|f| {
        error!("bincode decode error: {:?}", f);
        ApiError::Decoded
    })
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use super::*;

    #[test]
    fn test_bincode_encode() {
        let now = SystemTime::now();
        let str = bincode_encode("梦幻西游：时空");
        println!("{}", str);
        println!("{}", bincode_decode::<String>(&str));
        println!("{}", now.elapsed().unwrap().as_millis());
    }
    #[test]
    fn test_bincode_encode2() {
        let now = SystemTime::now();
        let str = bincode_encode("梦幻西游：时空");
        println!("{}", str);
        let str = bincode_encode("梦幻西游：时空1");
        println!("{}", str);
        let str = bincode_encode("test1!");
        println!("{}", str);
        println!("{}", now.elapsed().unwrap().as_millis());
    }
    #[test]
    fn test_bincode_decode() {
        let now = SystemTime::now();
        let str: String = bincode_encode(None::<String>);
        println!("{}", str);
        let str: String = bincode_decode("dedCHddxddd-Y1p8vdC");
        println!("{}", str);
        println!("{}", now.elapsed().unwrap().as_millis());
    }
}
