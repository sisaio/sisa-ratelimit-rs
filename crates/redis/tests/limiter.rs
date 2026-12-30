//! The Redis limiter against a real server in Docker.

use std::time::Duration;

use sisa_ratelimit_core::{Decision, FailMode, Quota, RateLimiter};
use sisa_ratelimit_redis::{
    RedisRateLimitError, RedisRateLimiter,
    redis::{self, aio::ConnectionManager},
};
use testcontainers_modules::{
    redis::{REDIS_PORT, Redis},
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

async fn server() -> (ContainerAsync<Redis>, ConnectionManager) {
    let image = std::env::var("REDIS_IMAGE").unwrap_or_else(|_| "redis:8-alpine".into());
    let (name, tag) = image.rsplit_once(':').expect("REDIS_IMAGE is name:tag");
    let container = Redis::default()
        .with_name(name)
        .with_tag(tag)
        .start()
        .await
        .expect("Docker must be running to start Redis for the tests");
    let port = container
        .get_host_port_ipv4(REDIS_PORT)
        .await
        .expect("the container maps the Redis port");
    let client =
        redis::Client::open(format!("redis://127.0.0.1:{port}")).expect("a valid Redis URL");
    (
        container,
        client
            .get_connection_manager()
            .await
            .expect("Redis accepts a connection"),
    )
}

fn limiter(connection: ConnectionManager, prefix: &str) -> RedisRateLimiter {
    RedisRateLimiter::new(connection, prefix).with_timeout(Duration::from_secs(2))
}

#[tokio::test]
async fn the_burst_goes_at_once_then_waits_one_interval() {
    let (_server, connection) = server().await;
    let limiter = limiter(connection, "test");
    let quota = Quota::per_minute(3);

    for expected in [2, 1, 0] {
        match limiter.check("key", &quota, 1).await.unwrap() {
            Decision::Allow {
                remaining,
                reset_after,
            } => {
                assert_eq!(remaining, expected);
                assert!(reset_after <= Duration::from_secs(60));
            }
            Decision::Deny { .. } => panic!("the burst is 3"),
        }
    }
    let retry_after = limiter.check("key", &quota, 1).await.unwrap().retry_after();
    assert!(
        retry_after > Duration::from_secs(19) && retry_after <= Duration::from_secs(20),
        "{retry_after:?}"
    );
}

// A sixth of a second is no whole number of milliseconds. The checks of a key arrive together, so
// little time passes on the server between them to make up for a rounding.
#[tokio::test]
async fn a_burst_of_an_uneven_interval_is_whole() {
    let (_server, connection) = server().await;
    let limiter = limiter(connection, "test");
    let quota = Quota::per_second(6);

    for round in 0..50 {
        let key = format!("key-{round}");
        let check = || limiter.check(&key, &quota, 1);
        let decisions = tokio::join!(check(), check(), check(), check(), check(), check());
        let mut remaining: Vec<u32> = <[_; 6]>::from(decisions)
            .into_iter()
            .map(|decision| match decision.unwrap() {
                Decision::Allow { remaining, .. } => remaining,
                Decision::Deny { retry_after } => panic!("denied for {retry_after:?}"),
            })
            .collect();
        remaining.sort_unstable();
        assert_eq!(remaining, [0, 1, 2, 3, 4, 5]);

        assert!(!check().await.unwrap().is_allowed());
    }
}

#[tokio::test]
async fn a_unit_comes_back_after_one_interval() {
    let (_server, connection) = server().await;
    let limiter = limiter(connection, "test");
    let quota = Quota::new(2, Duration::from_millis(400));

    assert!(limiter.check("key", &quota, 2).await.unwrap().is_allowed());
    let denied = limiter.check("key", &quota, 1).await.unwrap();
    assert!(!denied.is_allowed());
    tokio::time::sleep(denied.retry_after()).await;
    assert!(limiter.check("key", &quota, 1).await.unwrap().is_allowed());
}

#[tokio::test]
async fn keys_quotas_and_prefixes_are_separate_and_a_denial_spends_nothing() {
    let (_server, connection) = server().await;
    let limiter = limiter(connection.clone(), "test");
    let quota = Quota::per_hour(10);

    assert!(
        limiter
            .check("first", &quota, 7)
            .await
            .unwrap()
            .is_allowed()
    );
    assert!(
        !limiter
            .check("first", &quota, 4)
            .await
            .unwrap()
            .is_allowed()
    );
    assert!(
        limiter
            .check("first", &quota, 3)
            .await
            .unwrap()
            .is_allowed()
    );
    assert!(
        limiter
            .check("second", &quota, 10)
            .await
            .unwrap()
            .is_allowed()
    );
    let smaller_burst = quota.with_burst(5);
    let a_little_longer = Quota::new(10, quota.period + Duration::from_nanos(1));
    for other in [smaller_burst, a_little_longer] {
        assert!(
            limiter
                .check("first", &other, 5)
                .await
                .unwrap()
                .is_allowed()
        );
    }
    let other_app = RedisRateLimiter::new(connection, "other");
    assert!(
        other_app
            .check("first", &quota, 10)
            .await
            .unwrap()
            .is_allowed()
    );
    assert!(matches!(
        limiter.check("first", &quota, 11).await,
        Err(RedisRateLimitError::RateLimit(_))
    ));
}

#[tokio::test]
async fn a_server_that_is_gone_fails_open_or_closed_as_asked() {
    let (server, connection) = server().await;
    let limiter = limiter(connection, "test").with_timeout(Duration::from_millis(200));
    let quota = Quota::per_minute(1);
    server.stop().await.unwrap();

    assert!(limiter.check("key", &quota, 1).await.is_err());
    let open = limiter.check_or("key", &quota, 1, FailMode::Open).await;
    assert!(open.unwrap().is_allowed());
    let closed = limiter.check_or("key", &quota, 1, FailMode::Closed).await;
    assert!(closed.is_err());
}
