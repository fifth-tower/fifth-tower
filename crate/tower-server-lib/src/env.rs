#[derive(Debug, PartialEq, Eq, Hash)]
pub enum EnvKey {
    DatabaseUrl,
    AuthIssuer,
    ClientId,
    ClientSecret,
    ClientCallback,
}
