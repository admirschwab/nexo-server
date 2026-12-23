use super::*;

fn min(version: &str) -> Option<(String, (u64, u64, u64))> {
    Some((version.to_string(), parse_version(version).unwrap()))
}

#[test]
fn parse_version_accepts_three_numbers() {
    assert_eq!(parse_version("0.2.0"), Some((0, 2, 0)));
    assert_eq!(parse_version("1.10.300"), Some((1, 10, 300)));
    assert_eq!(parse_version(" 0.2.5\n"), Some((0, 2, 5)));
}

#[test]
fn parse_version_rejects_anything_else() {
    for version in ["", "0.2", "0.2.0.1", "v0.2.0", "0.2.x", "0..2", "-1.0.0", "0.2.0-beta"] {
        assert_eq!(parse_version(version), None, "{version:?}");
    }
}

#[test]
fn every_version_is_allowed_without_minimum() {
    assert!(check_version(Some("0.0.1"), None).is_ok());
    assert!(check_version(None, None).is_ok());
}

#[test]
fn versions_are_compared_as_numbers() {
    let minimum = || min("0.2.10");

    assert!(check_version(Some("0.2.10"), minimum()).is_ok());
    assert!(check_version(Some("0.2.11"), minimum()).is_ok());
    assert!(check_version(Some("0.3.0"), minimum()).is_ok());
    assert!(check_version(Some("1.0.0"), minimum()).is_ok());

    // Als Text wäre "0.2.9" größer als "0.2.10"
    assert!(check_version(Some("0.2.9"), minimum()).is_err());
    assert!(check_version(Some("0.1.99"), minimum()).is_err());
}

#[test]
fn missing_or_unreadable_version_is_rejected_when_a_minimum_is_set() {
    // Clients vor 0.2.0 schicken keine Version
    assert!(check_version(None, min("0.2.0")).is_err());
    assert!(check_version(Some("garbage"), min("0.2.0")).is_err());
}

#[test]
fn rejection_tells_the_user_what_to_do() {
    let message = check_version(Some("0.2.1"), min("0.2.5")).unwrap_err();

    assert!(message.contains("0.2.5"), "{message}");
    assert!(message.contains("0.2.1"), "{message}");
    // Beide Befehle, der Server kennt das System des Clients nicht
    assert!(message.contains(INSTALL_COMMAND_WINDOWS), "{message}");
    assert!(message.contains(INSTALL_COMMAND_UNIX), "{message}");

    let message = check_version(None, min("0.2.5")).unwrap_err();
    assert!(message.contains("an older version"), "{message}");
}
