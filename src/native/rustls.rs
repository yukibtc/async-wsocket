// Copyright (c) 2022-2024 Yuki Kishimoto
// Distributed under the MIT software license

use std::sync::Arc;

use tokio_rustls::rustls::crypto::CryptoProvider;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_tungstenite::tungstenite::error::TlsError;
use tokio_tungstenite::tungstenite::Error as WsError;

use super::Error;

/// Build the TLS config with an explicit crypto provider.
///
/// `ClientConfig::builder` panics if the dependency graph enables more than one provider.
pub(super) fn client_config() -> Result<Arc<ClientConfig>, Error> {
    let config = ClientConfig::builder_with_provider(crypto_provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| WsError::Tls(TlsError::from(e)))?
        .with_root_certificates(root_store()?)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// The provider installed by the app, otherwise the one of the enabled feature.
fn crypto_provider() -> Arc<CryptoProvider> {
    // `ring` is a default feature: if both are enabled, `aws_lc_rs` is the one asked for.
    #[cfg(feature = "aws_lc_rs")]
    use tokio_rustls::rustls::crypto::aws_lc_rs::default_provider;
    #[cfg(not(feature = "aws_lc_rs"))]
    use tokio_rustls::rustls::crypto::ring::default_provider;

    CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(default_provider()))
}

fn root_store() -> Result<RootCertStore, Error> {
    let mut store = RootCertStore::empty();

    #[cfg(feature = "rustls-tls-native-roots")]
    {
        let result = rustls_native_certs::load_native_certs();

        #[cfg(not(feature = "rustls-tls-webpki-roots"))]
        if result.certs.is_empty() {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "no native root CA certificates found (errors: {:?})",
                    result.errors
                ),
            )));
        }

        store.add_parsable_certificates(result.certs);
    }

    #[cfg(feature = "rustls-tls-webpki-roots")]
    store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    Ok(store)
}
