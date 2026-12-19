//! Integration test untuk autentikasi, manajemen akun, isolasi data, dan
//! persistensi database SQLite.

use rusqlite::Connection;
use safelogin_kampus::auth::{AuthError, AuthService};
use safelogin_kampus::database::Database;
use safelogin_kampus::models::activity;

fn service() -> AuthService {
    AuthService::new(Database::open_in_memory().expect("database in-memory harus bisa dibuka"))
}

#[test]
fn register_and_login_successfully() {
    let mut auth = service();

    let registered = auth.register("Budi_01", "Rahasia123").unwrap();
    assert!(registered.id > 0);
    assert_eq!(registered.username, "budi_01");
    assert!(!registered.created_at.is_empty());
    assert!(!registered.updated_at.is_empty());

    let logged_in = auth.login("BUDI_01", "Rahasia123").unwrap();
    assert_eq!(logged_in.id, registered.id);
    assert_eq!(logged_in.username, "budi_01");

    let logs = auth.get_activity_logs(registered.id).unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].activity, activity::LOGIN);
    assert_eq!(logs[1].activity, activity::REGISTER);
    assert!(logs.iter().all(|log| log.user_id == registered.id));
}

#[test]
fn login_rejects_wrong_password_unknown_user_and_empty_input() {
    let mut auth = service();
    let user = auth.register("budi", "Rahasia123").unwrap();

    assert!(matches!(
        auth.login("budi", "Rahasia124"),
        Err(AuthError::InvalidCredentials)
    ));
    assert!(matches!(
        auth.login("tidak_ada", "Rahasia123"),
        Err(AuthError::InvalidCredentials)
    ));
    assert!(matches!(
        auth.login("", "Rahasia123"),
        Err(AuthError::InvalidCredentials)
    ));
    assert!(matches!(
        auth.login("budi", ""),
        Err(AuthError::InvalidCredentials)
    ));

    // Login gagal tidak boleh menambah riwayat aktivitas.
    let logs = auth.get_activity_logs(user.id).unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].activity, activity::REGISTER);
}

#[test]
fn duplicate_username_is_rejected_case_insensitively() {
    let mut auth = service();
    let first = auth.register("Budi_01", "Rahasia123").unwrap();
    assert_eq!(first.username, "budi_01");

    for duplicate in ["budi_01", "BUDI_01", "  Budi_01  "] {
        assert!(
            matches!(
                auth.register(duplicate, "PasswordLain1"),
                Err(AuthError::UsernameTaken)
            ),
            "username duplikat '{duplicate}' seharusnya ditolak"
        );
    }

    // Akun asli tetap bisa login dengan password aslinya.
    assert!(auth.login("budi_01", "Rahasia123").is_ok());
}

#[test]
fn registration_validates_username_and_password() {
    let mut auth = service();

    let invalid_usernames = [
        "",
        "   ",
        "ab",
        "1budi",
        "_budi",
        "budi siswa",
        "budi!",
        "budi@kampus",
        "budi.fajar",
        "abcdefghijklmnopqrstuvwxyz12345", // 31 karakter
    ];
    for username in invalid_usernames {
        assert!(
            matches!(
                auth.register(username, "Rahasia123"),
                Err(AuthError::InvalidUsername(_))
            ),
            "username '{username}' seharusnya ditolak"
        );
    }

    let weak_passwords = [
        "Pendek1",    // 7 karakter
        "semuahuruf", // tanpa angka
        "12345678",   // tanpa huruf
        "        ",   // hanya spasi
    ];
    for password in weak_passwords {
        assert!(
            matches!(
                auth.register("budi", password),
                Err(AuthError::WeakPassword(_))
            ),
            "password '{password}' seharusnya ditolak"
        );
    }

    let too_long = format!("a1{}", "a".repeat(127)); // 129 karakter
    assert!(matches!(
        auth.register("budi", &too_long),
        Err(AuthError::WeakPassword(_))
    ));

    let valid = auth.register("  Siti_02  ", "Rahasia123").unwrap();
    assert_eq!(valid.username, "siti_02");
}

#[test]
fn passwords_are_hashed_and_data_persists_across_database_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let db_path = directory.path().join("safelogin_test.db");
    let plaintext_password = "SandiKuat9";

    {
        let mut auth = AuthService::new(Database::open(&db_path).unwrap());
        let user = auth.register("siti", plaintext_password).unwrap();
        assert_eq!(user.username, "siti");
    }

    // Periksa isi mentah SQLite: password tidak boleh tersimpan sebagai plaintext.
    {
        let connection = Connection::open(&db_path).unwrap();
        let (username, password_hash, created_at, updated_at): (String, String, String, String) =
            connection
                .query_row(
                    "SELECT username, password_hash, created_at, updated_at
                     FROM users WHERE username = ?1",
                    ["siti"],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .unwrap();

        assert_eq!(username, "siti");
        assert_ne!(password_hash, plaintext_password);
        assert!(!password_hash.contains(plaintext_password));
        assert!(password_hash.starts_with("$argon2id$"));
        assert!(!created_at.is_empty());
        assert!(!updated_at.is_empty());

        let activities: Vec<String> = connection
            .prepare("SELECT activity FROM activity_logs ORDER BY id")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(activities, vec![activity::REGISTER.to_string()]);
        assert!(activities
            .iter()
            .all(|log| !log.contains(plaintext_password)));
    }

    // Buka ulang database dari file: akun dan riwayat harus tetap ada.
    {
        let mut auth = AuthService::new(Database::open(&db_path).unwrap());
        assert!(matches!(
            auth.login("siti", "PasswordSalah1"),
            Err(AuthError::InvalidCredentials)
        ));
        let user = auth.login("siti", plaintext_password).unwrap();
        assert_eq!(user.username, "siti");

        let logs = auth.get_activity_logs(user.id).unwrap();
        assert!(logs.iter().any(|log| log.activity == activity::REGISTER));
        assert!(logs.iter().any(|log| log.activity == activity::LOGIN));
    }
}

#[test]
fn change_username_requires_current_password_and_unique_username() {
    let mut auth = service();
    let alice = auth.register("alice", "SandiAlice1").unwrap();
    let bob = auth.register("bob", "SandiBob123").unwrap();

    assert!(matches!(
        auth.change_username(alice.id, "PasswordSalah1", "alice_baru"),
        Err(AuthError::InvalidCurrentPassword)
    ));
    assert!(matches!(
        auth.change_username(alice.id, "SandiAlice1", "bob"),
        Err(AuthError::UsernameTaken)
    ));
    assert!(matches!(
        auth.change_username(alice.id, "SandiAlice1", "ALICE"),
        Err(AuthError::UsernameUnchanged)
    ));
    assert!(matches!(
        auth.change_username(alice.id, "SandiAlice1", "x"),
        Err(AuthError::InvalidUsername(_))
    ));

    let updated = auth
        .change_username(alice.id, "SandiAlice1", "  Alice_Baru  ")
        .unwrap();
    assert_eq!(updated.id, alice.id);
    assert_eq!(updated.username, "alice_baru");
    assert_eq!(updated.created_at, alice.created_at);

    assert!(matches!(
        auth.login("alice", "SandiAlice1"),
        Err(AuthError::InvalidCredentials)
    ));
    let logged_in = auth.login("alice_baru", "SandiAlice1").unwrap();
    assert_eq!(logged_in.id, alice.id);

    // Akun lain tidak terpengaruh.
    assert!(auth.login("bob", "SandiBob123").is_ok());
    assert_eq!(auth.get_user(bob.id).unwrap().username, "bob");

    let logs = auth.get_activity_logs(alice.id).unwrap();
    assert!(logs
        .iter()
        .any(|log| log.activity == activity::CHANGE_USERNAME));
}

#[test]
fn change_password_requires_current_password_confirmation_and_policy() {
    let mut auth = service();
    let user = auth.register("andi", "SandiLama1").unwrap();

    assert!(matches!(
        auth.change_password(user.id, "SandiLama1", "SandiBaru2", "SandiBeda3"),
        Err(AuthError::PasswordMismatch)
    ));
    assert!(matches!(
        auth.change_password(user.id, "SalahSekali1", "SandiBaru2", "SandiBaru2"),
        Err(AuthError::InvalidCurrentPassword)
    ));
    assert!(matches!(
        auth.change_password(user.id, "SandiLama1", "pendek", "pendek"),
        Err(AuthError::WeakPassword(_))
    ));
    assert!(matches!(
        auth.change_password(user.id, "", "SandiBaru2", "SandiBaru2"),
        Err(AuthError::InvalidCurrentPassword)
    ));
    assert!(matches!(
        auth.change_password(user.id, "SandiLama1", "SandiLama1", "SandiLama1"),
        Err(AuthError::SamePassword)
    ));

    auth.change_password(user.id, "SandiLama1", "SandiBaru2", "SandiBaru2")
        .unwrap();

    assert!(matches!(
        auth.login("andi", "SandiLama1"),
        Err(AuthError::InvalidCredentials)
    ));
    let logged_in = auth.login("andi", "SandiBaru2").unwrap();
    assert_eq!(logged_in.id, user.id);

    let logs = auth.get_activity_logs(user.id).unwrap();
    assert!(logs
        .iter()
        .any(|log| log.activity == activity::CHANGE_PASSWORD));
}

#[test]
fn activity_logs_and_data_access_are_isolated_per_user() {
    let mut auth = service();

    let alice = auth.register("alice", "SandiAlice1").unwrap();
    auth.login("alice", "SandiAlice1").unwrap();
    auth.record_activity(alice.id, activity::CRYPTO_SHA256_TEXT)
        .unwrap();
    auth.logout(alice.id).unwrap();

    let bob = auth.register("bob", "SandiBob123").unwrap();
    auth.login("bob", "SandiBob123").unwrap();
    auth.record_activity(bob.id, activity::CRYPTO_HMAC_GENERATE)
        .unwrap();
    auth.logout(bob.id).unwrap();

    let alice_logs = auth.get_activity_logs(alice.id).unwrap();
    let bob_logs = auth.get_activity_logs(bob.id).unwrap();

    assert_eq!(alice_logs.len(), 4);
    assert_eq!(bob_logs.len(), 4);
    assert!(alice_logs.iter().all(|log| log.user_id == alice.id));
    assert!(bob_logs.iter().all(|log| log.user_id == bob.id));

    assert!(alice_logs
        .iter()
        .any(|log| log.activity == activity::CRYPTO_SHA256_TEXT));
    assert!(alice_logs
        .iter()
        .any(|log| log.activity == activity::LOGOUT));
    assert!(!alice_logs
        .iter()
        .any(|log| log.activity == activity::CRYPTO_HMAC_GENERATE));

    assert!(bob_logs
        .iter()
        .any(|log| log.activity == activity::CRYPTO_HMAC_GENERATE));
    assert!(!bob_logs
        .iter()
        .any(|log| log.activity == activity::CRYPTO_SHA256_TEXT));

    // User yang tidak ada tidak memiliki riwayat apa pun.
    assert!(auth.get_activity_logs(999_999).unwrap().is_empty());
}

#[test]
fn profile_data_can_be_read_and_logout_is_recorded() {
    let mut auth = service();
    let user = auth.register("citra", "SandiCitra1").unwrap();

    let profile = auth.get_user(user.id).unwrap();
    assert_eq!(profile.id, user.id);
    assert_eq!(profile.username, "citra");
    assert_eq!(profile.created_at, user.created_at);

    auth.logout(user.id).unwrap();
    let logs = auth.get_activity_logs(user.id).unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].activity, activity::LOGOUT);

    assert!(matches!(
        auth.get_user(999_999),
        Err(AuthError::UserNotFound)
    ));
}
