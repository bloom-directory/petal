//! JSON records in the Petal's store, with failures as route errors.
//!
//! Each function comes in two forms: `get_json(key, …)` calls Bloom, and
//! `get_json_with(&mut host, key, …)` takes the [`Host`] the caller already
//! holds, so the code around it runs in a test.
//!
//! The key `creds` and every key under `creds/` are in the secret namespace,
//! as for [`crate::sdk::store_get`] and [`crate::sdk::store_put`]; every
//! other key is state.
//!
//! A record that cannot be decoded or encoded is a `-4` that names the key
//! and, for a decode, where the JSON failed. It never carries serde's own
//! text, which can quote the record's values, so no stored value, secret or
//! not, reaches the error.

use crate::host::{BloomHost, Host};
use crate::{DispatchResponse, backend, host_error, is_safe_segment};

/// Read and decode the record at `key`. A missing key is `Ok(None)`.
///
/// Errors: [`host_error`] for a failed read, including `-4` for a value over
/// `max_bytes`; `-4` when the stored bytes are not a `T`, naming the line
/// and column where decoding stopped but none of the record's values.
pub fn get_json<T: serde::de::DeserializeOwned>(
    key: &str,
    max_bytes: usize,
) -> Result<Option<T>, DispatchResponse> {
    get_json_with(&mut BloomHost, key, max_bytes)
}

/// [`get_json`] against the caller's host.
pub fn get_json_with<H: Host + ?Sized, T: serde::de::DeserializeOwned>(
    host: &mut H,
    key: &str,
    max_bytes: usize,
) -> Result<Option<T>, DispatchResponse> {
    let Some(bytes) = host.store_get_opt(key, max_bytes).map_err(host_error)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes).map(Some).map_err(|err| {
        backend(format!(
            "stored record {key} is unreadable: {}",
            decode_failure(&err)
        ))
    })
}

/// Encode `value` and store it at `key`, replacing what was there.
pub fn put_json<T: serde::Serialize + ?Sized>(
    key: &str,
    value: &T,
) -> Result<(), DispatchResponse> {
    put_json_with(&mut BloomHost, key, value)
}

/// [`put_json`] against the caller's host.
pub fn put_json_with<H: Host + ?Sized, T: serde::Serialize + ?Sized>(
    host: &mut H,
    key: &str,
    value: &T,
) -> Result<(), DispatchResponse> {
    let bytes = encode(key, value)?;
    host.store_put(key, &bytes, false).map_err(host_error)
}

/// Encode `value` and store it at `key` only if the key is free.
///
/// Bloom answers a taken key with `denied: store key already exists`, so that
/// is a `-2` here like any other refusal, with the message [`host_error`]
/// gives it. From Bloom v0.5.2, `bloom vfs` shows that message after
/// `permission denied: `; the mount reports only EACCES. A route that should
/// say "that id is taken" calls [`Host::store_put_new`] and matches
/// `HostStatus::Denied` itself.
pub fn put_json_new<T: serde::Serialize + ?Sized>(
    key: &str,
    value: &T,
) -> Result<(), DispatchResponse> {
    put_json_new_with(&mut BloomHost, key, value)
}

/// [`put_json_new`] against the caller's host.
pub fn put_json_new_with<H: Host + ?Sized, T: serde::Serialize + ?Sized>(
    host: &mut H,
    key: &str,
    value: &T,
) -> Result<(), DispatchResponse> {
    let bytes = encode(key, value)?;
    host.store_put_new(key, &bytes, false).map_err(host_error)
}

/// The names of the records directly under `prefix`, with `suffix` removed,
/// sorted.
///
/// `list_names("drafts/", ".json", max_bytes)` turns the key `drafts/7.json`
/// into `7`. It leaves out keys that do not end in `suffix`, keys whose name
/// still holds a `/` once `suffix` is removed, such as `drafts/7/plan.json`
/// here, and any name that is not a safe path segment, so every name can be
/// listed as a directory entry. Pass `""` to keep whole names.
///
/// `suffix` may hold a `/`: `list_names("drafts/", "/plan.json", max_bytes)`
/// turns `drafts/7/plan.json` into `7`, so it lists the directories that hold
/// that file.
///
/// It drops the names it leaves out without an error, so it does not suit a
/// count that must include every record, such as a spending total; use
/// [`crate::sdk::store_list`] there.
///
/// `prefix` must be empty or end in `/`: without the `/`, `drafts` would
/// also match `drafts2/…`. The prefix `creds`, or one under `creds/`, lists
/// the secret namespace, as [`crate::sdk::store_list`] does.
///
/// `max_bytes` bounds the listing: the bytes of every key under `prefix`,
/// before `suffix` and deeper keys are filtered out. A larger listing is a
/// `-4` that says how many bytes it needs.
///
/// Do not list wallets or accounts this way. Bloom lists a `[wallet]`
/// directory from its own projection; use `account_listing!()`.
pub fn list_names(
    prefix: &str,
    suffix: &str,
    max_bytes: usize,
) -> Result<Vec<String>, DispatchResponse> {
    list_names_with(&mut BloomHost, prefix, suffix, max_bytes)
}

/// [`list_names`] against the caller's host.
pub fn list_names_with<H: Host + ?Sized>(
    host: &mut H,
    prefix: &str,
    suffix: &str,
    max_bytes: usize,
) -> Result<Vec<String>, DispatchResponse> {
    if !(prefix.is_empty() || prefix.ends_with('/')) {
        return Err(backend(format!(
            "list_names prefix {prefix:?} must end in '/'"
        )));
    }
    let keys = host.store_list(prefix, max_bytes).map_err(host_error)?;
    let mut names: Vec<String> = keys
        .iter()
        .filter_map(|key| key.strip_prefix(prefix)?.strip_suffix(suffix))
        .filter(|name| is_safe_segment(name) && !name.contains('/'))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

/// Why a record did not decode, without serde's text: that quotes the
/// values it could not use, such as `invalid type: string "…"`.
fn decode_failure(err: &serde_json::Error) -> String {
    let kind = match err.classify() {
        serde_json::error::Category::Syntax => "not valid JSON",
        serde_json::error::Category::Eof => "JSON that ends early",
        serde_json::error::Category::Data => "JSON of another shape",
        serde_json::error::Category::Io => "a read error",
    };
    format!("{kind} at line {} column {}", err.line(), err.column())
}

/// Encode `value`. A failure says only that it failed: serde's text, or a
/// `Serialize` implementation's own error, can quote the value.
fn encode<T: serde::Serialize + ?Sized>(key: &str, value: &T) -> Result<Vec<u8>, DispatchResponse> {
    serde_json::to_vec(value)
        .map_err(|_| backend(format!("record {key} cannot be encoded as JSON")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DispatchResponse;
    use crate::host::Host;
    use crate::testing::FakeHost;

    #[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
    struct Draft {
        amount: String,
    }

    fn error(response: DispatchResponse) -> (i32, String) {
        match response {
            DispatchResponse::Error { code, message } => (code, message),
            other => panic!("{other:?}"),
        }
    }

    fn draft() -> Draft {
        Draft { amount: "5".into() }
    }

    #[test]
    fn a_record_round_trips_and_a_missing_one_is_none() {
        let mut host = FakeHost::new();
        assert_eq!(
            get_json_with::<_, Draft>(&mut host, "drafts/alice/7.json", 1024).unwrap(),
            None
        );
        put_json_with(&mut host, "drafts/alice/7.json", &draft()).unwrap();
        assert_eq!(
            host.state("drafts/alice/7.json"),
            Some(&br#"{"amount":"5"}"#[..])
        );
        assert_eq!(
            get_json_with::<_, Draft>(&mut host, "drafts/alice/7.json", 1024).unwrap(),
            Some(draft())
        );
        // A second write replaces the first.
        put_json_with(
            &mut host,
            "drafts/alice/7.json",
            &Draft { amount: "6".into() },
        )
        .unwrap();
        assert_eq!(
            get_json_with::<_, Draft>(&mut host, "drafts/alice/7.json", 1024)
                .unwrap()
                .unwrap()
                .amount,
            "6"
        );
    }

    #[test]
    fn a_record_that_cannot_be_read_is_a_backend_error() {
        let mut host = FakeHost::new();
        host.with_state("drafts/7.json", br#"{"amount":5}"#);
        assert_eq!(
            error(get_json_with::<_, Draft>(&mut host, "drafts/7.json", 1024).unwrap_err()),
            (
                -4,
                "stored record drafts/7.json is unreadable: JSON of another shape at line 1 column 11"
                    .into()
            )
        );
        host.with_state("drafts/8.json", br#"{"amount":"5""#)
            .with_state("drafts/9.json", b"amount");
        assert_eq!(
            error(get_json_with::<_, Draft>(&mut host, "drafts/8.json", 1024).unwrap_err()).1,
            "stored record drafts/8.json is unreadable: JSON that ends early at line 1 column 13"
        );
        assert_eq!(
            error(get_json_with::<_, Draft>(&mut host, "drafts/9.json", 1024).unwrap_err()).1,
            "stored record drafts/9.json is unreadable: not valid JSON at line 1 column 1"
        );
        // Over the limit is not "missing".
        let (code, message) =
            error(get_json_with::<_, Draft>(&mut host, "drafts/7.json", 4).unwrap_err());
        assert_eq!(
            (code, message.as_str()),
            (-4, "buffer too small: needs 12 bytes")
        );
    }

    #[test]
    fn a_failed_host_call_keeps_bloom_s_status() {
        let mut host = FakeHost::new();
        host.fail_next("store_get_opt", "denied: store")
            .fail_next("store_put", "backend: store put: disk full")
            .fail_next("store_list", "invalid: store prefix");
        let (code, message) =
            error(get_json_with::<_, Draft>(&mut host, "drafts/7.json", 1024).unwrap_err());
        assert_eq!(code, -2);
        if cfg!(feature = "host-error-detail") {
            assert_eq!(message, "denied: store");
        } else {
            assert_eq!(message, "denied");
        }
        assert_eq!(
            error(put_json_with(&mut host, "drafts/7.json", &draft()).unwrap_err()),
            (-4, "backend: store put: disk full".into())
        );
        assert_eq!(
            error(list_names_with(&mut host, "drafts/", ".json", 1024).unwrap_err()).0,
            -3
        );
    }

    #[test]
    fn put_json_new_keeps_the_first_record() {
        let mut host = FakeHost::new();
        put_json_new_with(&mut host, "drafts/7.json", &draft()).unwrap();
        let (code, message) = error(
            put_json_new_with(&mut host, "drafts/7.json", &Draft { amount: "6".into() })
                .unwrap_err(),
        );
        assert_eq!(code, -2);
        if cfg!(feature = "host-error-detail") {
            assert_eq!(message, "denied: store key already exists");
        }
        assert_eq!(host.state("drafts/7.json"), Some(&br#"{"amount":"5"}"#[..]));
    }

    #[test]
    fn a_value_that_cannot_be_encoded_is_a_backend_error() {
        let mut host = FakeHost::new();
        let unencodable = std::collections::BTreeMap::from([((1, 2), 3)]);
        assert_eq!(
            error(put_json_with(&mut host, "a/b.json", &unencodable).unwrap_err()),
            (-4, "record a/b.json cannot be encoded as JSON".into())
        );
        assert!(host.calls().is_empty());
    }

    #[test]
    fn list_names_lists_the_records_directly_under_the_prefix() {
        let mut host = FakeHost::new();
        for key in [
            "drafts/alice/7.json",
            "drafts/alice/12.json",
            "drafts/alice/7/plan.json",
            "drafts/alice/notes.txt",
            "drafts/alice/.json",
            "drafts/alice/...json",
            "drafts/alice2/9.json",
            "drafts/bob/1.json",
        ] {
            host.with_state(key, b"{}");
        }
        assert_eq!(
            list_names_with(&mut host, "drafts/alice/", ".json", 1024).unwrap(),
            ["12", "7"]
        );
        // With no suffix a name is the whole last segment. Bloom's store
        // leaves dot-named keys out of a listing.
        assert_eq!(
            list_names_with(&mut host, "drafts/alice/", "", 1024).unwrap(),
            ["12.json", "7.json", "notes.txt"]
        );
        // A suffix with a `/` lists the directories that hold that file.
        assert_eq!(
            list_names_with(&mut host, "drafts/alice/", "/plan.json", 1024).unwrap(),
            ["7"]
        );
        assert!(
            list_names_with(&mut host, "drafts/carol/", ".json", 1024)
                .unwrap()
                .is_empty()
        );
        // The limit is the caller's, and it counts every key under the
        // prefix: here the four that are not dot-named, 85 bytes.
        assert_eq!(
            list_names_with(&mut host, "drafts/alice/", ".json", 85).unwrap(),
            ["12", "7"]
        );
        assert_eq!(
            error(list_names_with(&mut host, "drafts/alice/", ".json", 84).unwrap_err()),
            (-4, "buffer too small: needs 85 bytes".into())
        );
    }

    #[test]
    fn list_names_needs_a_prefix_that_ends_a_segment() {
        let mut host = FakeHost::new();
        host.with_state("drafts/alice/7.json", b"{}")
            .with_state("top.json", b"{}");
        // Without the slash this would also match `drafts/alice2/…`.
        let (code, message) =
            error(list_names_with(&mut host, "drafts/alice", ".json", 1024).unwrap_err());
        assert_eq!(code, -4);
        assert!(message.contains("must end in '/'"), "{message}");
        assert!(host.calls().is_empty());
        assert_eq!(
            list_names_with(&mut host, "", ".json", 1024).unwrap(),
            ["top"]
        );
    }

    #[test]
    fn no_error_quotes_a_stored_value() {
        let stored = br#""sk_live_9f8e7d""#;
        // serde's own text quotes the value it could not use.
        let serde_text = serde_json::from_slice::<Draft>(stored)
            .unwrap_err()
            .to_string();
        assert!(serde_text.contains("sk_live_9f8e7d"), "{serde_text}");

        let mut host = FakeHost::new();
        for key in ["creds/alice/api.json", "drafts/alice/7.json"] {
            host.with_state(key, stored);
            assert_eq!(
                error(get_json_with::<_, Draft>(&mut host, key, 1024).unwrap_err()),
                (
                    -4,
                    format!(
                        "stored record {key} is unreadable: JSON of another shape at line 1 column 16"
                    )
                )
            );
        }

        struct Refuses;
        impl serde::Serialize for Refuses {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("cannot encode sk_live_9f8e7d"))
            }
        }
        for key in ["creds/alice/new.json", "drafts/alice/8.json"] {
            let (code, message) = error(put_json_with(&mut host, key, &Refuses).unwrap_err());
            assert_eq!(code, -4);
            assert!(!message.contains("sk_live"), "{message}");
            let (_, message) = error(put_json_new_with(&mut host, key, &Refuses).unwrap_err());
            assert!(!message.contains("sk_live"), "{message}");
        }
    }

    #[test]
    fn a_record_under_creds_is_kept_in_the_secret_namespace() {
        let mut host = FakeHost::new();
        put_json_with(&mut host, "creds/alice/api.json", &draft()).unwrap();
        put_json_new_with(&mut host, "creds/alice/new.json", &draft()).unwrap();
        for key in ["creds/alice/api.json", "creds/alice/new.json"] {
            assert_eq!(host.secret(key), Some(&br#"{"amount":"5"}"#[..]));
            assert_eq!(
                get_json_with::<_, Draft>(&mut host, key, 1024).unwrap(),
                Some(draft())
            );
        }
        // A key that only starts with the same letters is state.
        put_json_with(&mut host, "credsx/7.json", &draft()).unwrap();
        assert!(host.state("credsx/7.json").is_some());
        assert_eq!(host.secret("credsx/7.json"), None);
    }

    #[test]
    fn list_names_under_creds_lists_secret_records() {
        let mut host = FakeHost::new();
        host.store_put("creds/keys/alice/treasury.txt", b"k", true)
            .unwrap();
        host.with_state("keys/alice/other.txt", b"x");
        assert_eq!(
            list_names_with(&mut host, "creds/keys/alice/", ".txt", 1024).unwrap(),
            ["treasury"]
        );
    }

    #[test]
    fn the_helpers_take_a_host_trait_object() {
        let account = crate::testing::wallet_account("alice", 0);
        let mut fake = FakeHost::new();
        fake.with_file(
            &account.address_evm_path(),
            b"0x52908400098527886E0F7030069857D2E4169EE7\n",
        );
        let host: &mut dyn Host = &mut fake;
        put_json_with(&mut *host, "drafts/7.json", &draft()).unwrap();
        put_json_new_with(&mut *host, "drafts/8.json", &draft()).unwrap();
        assert_eq!(
            get_json_with::<_, Draft>(&mut *host, "drafts/7.json", 1024).unwrap(),
            Some(draft())
        );
        assert_eq!(
            list_names_with(&mut *host, "drafts/", ".json", 1024).unwrap(),
            ["7", "8"]
        );
        assert_eq!(
            account.address_evm_from(&mut *host).unwrap(),
            "0x52908400098527886E0F7030069857D2E4169EE7"
        );
    }
}
