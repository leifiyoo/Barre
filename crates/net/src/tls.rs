use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::version::{TLS12, TLS13};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error, OtherError, SignatureScheme,
};
use rustls_platform_verifier::Verifier;
use sha2::{Digest, Sha256};
use thiserror::Error as ThisError;

use crate::NetError;

/// TLS 1.2 or newer. With `pinned`, exactly the certificate with this SHA-256 is
/// accepted, whatever the system thinks of it.
pub fn tls_config(pinned: Option<[u8; 32]>) -> Result<ClientConfig, NetError> {
    let provider = Arc::new(aws_lc_rs::default_provider());
    let system = Verifier::new(provider.clone()).map_err(|_| NetError::NoEncryption)?;
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&TLS13, &TLS12])
        .map_err(|_| NetError::NoEncryption)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Checker { system, pinned }))
        .with_no_client_auth();
    Ok(config)
}

/// Carries the certificate out of the handshake, so that the user can look at it.
#[derive(Debug, Clone, Copy, ThisError)]
#[error("the certificate was refused")]
struct Refused {
    fingerprint: [u8; 32],
    changed: bool,
}

#[derive(Debug)]
struct Checker {
    system: Verifier,
    pinned: Option<[u8; 32]>,
}

impl ServerCertVerifier for Checker {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let fingerprint: [u8; 32] = Sha256::digest(certificate).into();
        let refused = |changed| {
            let refused = Refused {
                fingerprint,
                changed,
            };
            let refused = OtherError(Arc::new(refused));
            Error::InvalidCertificate(CertificateError::Other(refused))
        };
        match self.pinned {
            Some(pinned) if pinned == fingerprint => Ok(ServerCertVerified::assertion()),
            // Even if the system trusts the new one: the user confirmed another.
            Some(_) => Err(refused(true)),
            None => self
                .system
                .verify_server_cert(certificate, chain, name, ocsp, now)
                .map_err(|_| refused(false)),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.system
            .verify_tls12_signature(message, certificate, signature)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.system
            .verify_tls13_signature(message, certificate, signature)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.system.supported_verify_schemes()
    }
}

/// What a failed handshake means for the user.
pub(crate) fn handshake_error(error: &std::io::Error) -> NetError {
    let inner = error.get_ref().and_then(|error| error.downcast_ref());
    match inner {
        Some(Error::InvalidCertificate(CertificateError::Other(OtherError(refused)))) => {
            match refused.downcast_ref::<Refused>() {
                Some(refused) if refused.changed => NetError::CertificateChanged {
                    fingerprint: refused.fingerprint,
                },
                Some(refused) => NetError::BadCertificate {
                    fingerprint: refused.fingerprint,
                },
                None => NetError::NoEncryption,
            }
        }
        Some(_) => NetError::NoEncryption,
        None => NetError::Unreachable,
    }
}
