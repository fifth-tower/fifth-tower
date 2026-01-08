use rust_decimal::Decimal;

pub fn round_dp_str(n: Decimal, dp: u32) -> String {
    let mut n = n.round_dp(dp);
    n.rescale(dp);
    n.to_string()
}
