//! Domain code shared by this Petal's route components.
//!
//! Route files under `route/files/` stay thin: they read their parameters,
//! call into modules here for reusable domain logic, and assemble the
//! response. Put code here only when it is substantial and reused; a
//! response that one route shows stays in that route file.
//!
//! Code here that calls Bloom takes a `&mut impl petal::host::Host` rather
//! than calling `petal::sdk` itself: a route file passes
//! `petal::host::BloomHost`, and a test passes `petal::testing::FakeHost`.
//! Take a `petal::WalletAccount` rather than a bare wallet string.

#[cfg(test)]
mod tests {
    use petal::testing::{FakeHost, wallet_account};

    #[test]
    fn reads_an_account_address_from_bloom_s_projection() {
        let account = wallet_account("main", 0);
        let mut host = FakeHost::new();
        host.with_file(
            &account.address_evm_path(),
            b"0x52908400098527886E0F7030069857D2E4169EE7\n",
        );
        assert_eq!(
            account.address_evm_from(&mut host).unwrap(),
            "0x52908400098527886E0F7030069857D2E4169EE7"
        );
        // The fake host logs every call, so a test can say what was read.
        assert_eq!(host.calls(), ["vfs_read wallets/main/0/address.evm"]);
    }

    #[test]
    fn an_account_without_an_evm_key_is_not_found() {
        let mut host = FakeHost::new();
        let error = wallet_account("main", 1)
            .address_evm_from(&mut host)
            .unwrap_err();
        assert!(
            matches!(error, petal::DispatchResponse::Error { code: -1, .. }),
            "{error:?}"
        );
    }
}
