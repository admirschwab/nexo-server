use super::*;
use std::net::Ipv4Addr;

fn ip(last_octet: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(203, 0, 113, last_octet))
}

// Lässt so viel Zeit vergehen, als wäre der Limiter `seconds` lang nicht benutzt worden
fn wait(limiter: &mut RateLimiter, seconds: f64) {
    limiter.last_refill = Instant::now()
        .checked_sub(Duration::from_secs_f64(seconds))
        .unwrap();
}

fn wait_ip(limiter: &IpRateLimiter, ip: IpAddr, seconds: f64) {
    let mut table = limiter.table.lock().unwrap();
    wait(table.limiters.get_mut(&ip).unwrap(), seconds);
}

#[test]
fn burst_is_allowed_then_denied() {
    let mut limiter = RateLimiter::new(20, 5.0);

    for _ in 0..20 {
        assert!(limiter.try_acquire());
    }

    assert!(!limiter.try_acquire());
}

#[test]
fn tokens_come_back_over_time() {
    let mut limiter = RateLimiter::new(20, 5.0);

    while limiter.try_acquire() {}

    // 5 pro Sekunde: nach einer Sekunde wieder 5 Nachrichten
    wait(&mut limiter, 1.0);

    for _ in 0..5 {
        assert!(limiter.try_acquire());
    }

    assert!(!limiter.try_acquire());
}

#[test]
fn tokens_never_exceed_the_burst() {
    let mut limiter = RateLimiter::new(5, 1.0);

    // Eine Stunde Pause ergibt trotzdem nur 5 am Stück
    wait(&mut limiter, 3600.0);

    for _ in 0..5 {
        assert!(limiter.try_acquire());
    }

    assert!(!limiter.try_acquire());
}

#[test]
fn slow_limit_allows_one_per_interval() {
    // Wie bei der Registrierung: 5 am Stück, danach eine pro Minute
    let mut limiter = RateLimiter::new(5, 1.0 / 60.0);

    while limiter.try_acquire() {}

    wait(&mut limiter, 30.0);
    assert!(!limiter.try_acquire());

    wait(&mut limiter, 61.0);
    assert!(limiter.try_acquire());
    assert!(!limiter.try_acquire());
}

#[test]
fn every_ip_has_its_own_limit() {
    let limiter = IpRateLimiter::new(2, 1.0 / 60.0);

    assert!(limiter.try_acquire(ip(1)));
    assert!(limiter.try_acquire(ip(1)));
    assert!(!limiter.try_acquire(ip(1)));

    assert!(limiter.try_acquire(ip(2)));
    assert!(limiter.try_acquire(ip(2)));
    assert!(!limiter.try_acquire(ip(2)));
}

#[test]
fn prune_forgets_ips_whose_bucket_is_full_again() {
    let limiter = IpRateLimiter::new(2, 1.0);

    limiter.try_acquire(ip(1));
    limiter.try_acquire(ip(2));

    // ip(1) hat sein Guthaben wieder, ip(2) noch nicht
    wait_ip(&limiter, ip(1), 10.0);
    limiter.prune();

    let table = limiter.table.lock().unwrap();
    assert!(!table.limiters.contains_key(&ip(1)));
    assert!(table.limiters.contains_key(&ip(2)));
}

#[test]
fn prune_does_not_reset_a_limited_ip() {
    let limiter = IpRateLimiter::new(2, 1.0 / 60.0);

    while limiter.try_acquire(ip(1)) {}

    limiter.prune();

    assert!(!limiter.try_acquire(ip(1)));
}
