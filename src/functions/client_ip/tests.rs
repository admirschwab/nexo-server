use super::*;
use axum::http::HeaderValue;
use std::net::{Ipv4Addr, Ipv6Addr};

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

fn peer(text: &str) -> SocketAddr {
    SocketAddr::new(ip(text), 50000)
}

fn forwarded(values: &[&str]) -> HeaderMap {
    let mut headers = HeaderMap::new();

    for value in values {
        headers.append("x-forwarded-for", HeaderValue::from_str(value).unwrap());
    }

    headers
}

fn localhost() -> Vec<IpAddr> {
    vec![IpAddr::V4(Ipv4Addr::LOCALHOST), IpAddr::V6(Ipv6Addr::LOCALHOST)]
}

#[test]
fn without_trusted_proxies_the_header_is_ignored() {
    let headers = forwarded(&["198.51.100.7"]);

    assert_eq!(client_ip(peer("203.0.113.1"), &headers, &[]), ip("203.0.113.1"));
    assert_eq!(client_ip(peer("127.0.0.1"), &headers, &[]), ip("127.0.0.1"));
}

#[test]
fn header_from_an_untrusted_client_is_ignored() {
    // Sonst könnte jeder Client sich eine neue Adresse ausdenken und die Limits umgehen
    let headers = forwarded(&["198.51.100.7"]);

    assert_eq!(client_ip(peer("203.0.113.1"), &headers, &localhost()), ip("203.0.113.1"));
}

#[test]
fn trusted_proxy_passes_on_the_client_address() {
    let headers = forwarded(&["198.51.100.7"]);

    assert_eq!(client_ip(peer("127.0.0.1"), &headers, &localhost()), ip("198.51.100.7"));
    assert_eq!(client_ip(peer("::1"), &headers, &localhost()), ip("198.51.100.7"));
}

#[test]
fn only_the_last_entry_counts() {
    // Die Einträge davor kann der Client selbst mitgeschickt haben
    let headers = forwarded(&["10.0.0.1, 1.2.3.4,198.51.100.7"]);

    assert_eq!(client_ip(peer("127.0.0.1"), &headers, &localhost()), ip("198.51.100.7"));

    // Auch über mehrere Header verteilt
    let headers = forwarded(&["10.0.0.1", "1.2.3.4, 198.51.100.7"]);

    assert_eq!(client_ip(peer("127.0.0.1"), &headers, &localhost()), ip("198.51.100.7"));
}

#[test]
fn missing_or_invalid_header_falls_back_to_the_proxy_address() {
    for headers in [HeaderMap::new(), forwarded(&["not an ip"]), forwarded(&["198.51.100.7, "]), forwarded(&[""])] {
        assert_eq!(client_ip(peer("127.0.0.1"), &headers, &localhost()), ip("127.0.0.1"));
    }
}

#[test]
fn ipv4_mapped_ipv6_addresses_are_normalized() {
    // Ein Dual-Stack-Socket meldet IPv4-Clients als ::ffff:a.b.c.d
    assert_eq!(client_ip(peer("::ffff:203.0.113.1"), &HeaderMap::new(), &[]), ip("203.0.113.1"));

    // Der Proxy wird auch in dieser Form erkannt
    let headers = forwarded(&["::ffff:198.51.100.7"]);

    assert_eq!(client_ip(peer("::ffff:127.0.0.1"), &headers, &localhost()), ip("198.51.100.7"));
}

#[test]
fn ipv6_client_address_is_passed_on() {
    let headers = forwarded(&["2001:db8::1"]);

    assert_eq!(client_ip(peer("127.0.0.1"), &headers, &localhost()), ip("2001:db8::1"));
}
