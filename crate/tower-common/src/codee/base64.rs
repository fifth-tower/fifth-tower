use std::sync::LazyLock;

use base64::{
    alphabet::Alphabet,
    engine::{general_purpose::NO_PAD, GeneralPurpose},
    Engine,
};
use codee::{Decoder, Encoder};

use super::{BytesFuser, Fuser, StringFuser, TowerBase64DecodeError};

const TOWER_ALPHABET: &str = "def89-WXYZabc_ABCDEFstuvwxyz012GHIghijkl567JKLMNmnopqr34OPQRSTUV";
static TOWER_ALPHABET_URL_SAFE: LazyLock<Alphabet> =
    LazyLock::new(|| Alphabet::new(TOWER_ALPHABET).unwrap());
static TOWER_NO_PAD: LazyLock<GeneralPurpose> =
    LazyLock::new(|| GeneralPurpose::new(&TOWER_ALPHABET_URL_SAFE, NO_PAD));

pub struct TowerBase64<C>(C);

impl<T, E> Encoder<T> for TowerBase64<E>
where
    E: Encoder<T, Encoded = Vec<u8>>,
{
    type Error = E::Error;
    type Encoded = String;

    fn encode(val: &T) -> Result<Self::Encoded, Self::Error> {
        let bytes = E::encode(val)?;
        let bytes = BytesFuser::fuse(bytes);

        let ret = TOWER_NO_PAD.encode(bytes);
        Ok(StringFuser::fuse(ret))
    }
}

impl<T, D> Decoder<T> for TowerBase64<D>
where
    D: Decoder<T, Encoded = [u8]>,
{
    type Error = TowerBase64DecodeError<D::Error>;
    type Encoded = str;

    fn decode(val: &Self::Encoded) -> Result<T, Self::Error> {
        let val = StringFuser::unfuse(val.to_string());
        let buf = TOWER_NO_PAD.decode(val)?;
        D::decode(&BytesFuser::unfuse(buf)).map_err(TowerBase64DecodeError::Decoder)
    }
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use codee::binary::BincodeSerdeCodec;

    use super::*;

    #[test]
    fn test_encode() {
        let now = SystemTime::now();
        let val = "http://".to_string();
        let bytes = BincodeSerdeCodec::encode(&val).unwrap();
        let ret = TOWER_NO_PAD.encode(bytes);
        println!("{}", ret);
        println!("{}", StringFuser::fuse(ret));
        print!("{:?}", now.elapsed())
    }
}
