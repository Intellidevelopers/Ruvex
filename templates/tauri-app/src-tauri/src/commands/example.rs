#[tauri::command]
pub(super) fn example() -> &'static str {
    "example is ready"
}

#[cfg(test)]
mod tests {
    #[test]
    fn responds_over_ipc() {
        assert_eq!(super::super::invoke("example"), "example is ready");
    }
}
