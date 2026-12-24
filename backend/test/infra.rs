use alunacast::{Inner, infra::crypto::Cipher, services::auth};
use tempfile::tempdir;

use crate::common::{admin, app};

#[test]
fn keys_round_trip_with_a_fresh_nonce() {
    let dir = tempdir().unwrap();
    let cipher = Cipher::load_or_create(&dir.path().join("a.key")).unwrap();
    let first = cipher.encrypt("abcd-1234").unwrap();
    assert_ne!(first, cipher.encrypt("abcd-1234").unwrap());
    assert_eq!(cipher.decrypt(&first).unwrap(), "abcd-1234");

    let same = Cipher::load_or_create(&dir.path().join("a.key")).unwrap();
    assert_eq!(same.decrypt(&first).unwrap(), "abcd-1234");
    let other = Cipher::load_or_create(&dir.path().join("b.key")).unwrap();
    assert!(other.decrypt(&first).is_err());
    assert!(cipher.decrypt("abcd").is_err());
}

#[tokio::test]
async fn data_survives_a_restart() {
    let (first, dir) = app().await;
    admin(&first).await;
    first.db.close().await;

    let second = Inner::open(dir.path()).await.unwrap();
    assert!(!auth::needs_setup(&second).await.unwrap());
}
