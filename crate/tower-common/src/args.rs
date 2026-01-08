use clap::Parser;

#[cfg(feature = "dev")]
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct TowerArgs {
    /// Name of the person to greet
    #[arg(short, long, default_value = "9c8p8m6bmdd6mM58_Ofcddedddsddd10bbnphqZ")]
    pub config: String,
}

#[cfg(not(feature = "dev"))]
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct TowerArgs {
    /// Name of the person to greet
    #[arg(
        short,
        long,
        default_value = "WdddydXqedmESjT_L3bqkNwyz1EjPvxdnZddjlbMdCAl"
    )]
    pub config: String,
}

#[cfg(test)]
mod tests {
    use crate::{bincode_decode, bincode_encode};

    #[test]
    fn test_str_to_filename() {
        let config = "http://api.5-tower.online";
        let tmp = bincode_encode(config);
        println!("{}", tmp);
        println!("{}", bincode_decode::<String>(&tmp));

        let config = "http://127.0.0.1:4000";
        let tmp = bincode_encode(config);
        println!("{}", tmp);
        println!("{}", bincode_decode::<String>(&tmp));

        let config = "http://";
        println!("{}", bincode_encode(config));
    }
}
