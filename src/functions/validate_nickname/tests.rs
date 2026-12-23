use super::*;

#[test]
fn valid_nicknames_are_accepted() {
    for nickname in ["abc", "Alice", "bob_42", "a-b-c", "___", &"x".repeat(NICKNAME_MAX_LENGTH)] {
        assert!(validate_nickname(nickname), "{nickname:?}");
    }
}

#[test]
fn invalid_nicknames_are_rejected() {
    for nickname in [
        "",
        "ab",
        &"x".repeat(NICKNAME_MAX_LENGTH + 1),
        "with space",
        "dot.ted",
        "émile",
        "äöü",
        "emoji👋",
        "tab\tbed",
        "new\nline",
        "semi;colon",
        "<script>",
    ] {
        assert!(!validate_nickname(nickname), "{nickname:?}");
    }
}
