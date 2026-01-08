pub fn str_to_option(value: String) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}
pub fn str_trim_to_option(value: String) -> Option<String> {
    str_to_option(value)
}
