use tower_common::Urlable;

pub enum StockResource {
    KhSecurities,
    Stock,
    StockPosition,
}
impl Urlable for StockResource {
    fn scope(&self) -> &str {
        match self {
            Self::KhSecurities => "/kh",
            Self::Stock => "/stock",
            Self::StockPosition => "/stock_position",
        }
    }
}
