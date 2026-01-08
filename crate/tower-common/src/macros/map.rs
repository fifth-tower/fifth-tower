///
/// ```rust
///  use std::collections::HashMap;
///  use tower_tower_server_lib::{Env, hashmap};
///
///  let map = hashmap! {
///         "key1" => 10,
///         "key2" => 20,
///         "key3" => 30,
///   };
///
///
/// ```
#[macro_export]
macro_rules! hashmap {
    ($( $key:expr => $value:expr ),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}
