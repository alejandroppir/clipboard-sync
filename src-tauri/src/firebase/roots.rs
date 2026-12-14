//! Root certificates the Firestore connection trusts: the ones of Windows and a copy of Mozilla's, together.
//!
//! - A fresh Windows (a VDI) downloads a root the first time something asks for it, so it may lack Google's:
//!   Mozilla's list has it.
//! - A company network may replace Google's certificate with its own, which only Windows trusts.
//!
//! The connection library only reads the Windows store, or else the file in `SSL_CERT_FILE`. This module writes
//! both lists to that file before each connection.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use schannel::cert_context::ValidUses;
use schannel::cert_store::CertStore;
use std::path::PathBuf;
use std::time::Duration;

const ENV: &str = "SSL_CERT_FILE";
const FILE: &str = "roots.pem";
/// The certificates Windows checks to accept a server, as the library's own reading of the store does.
const SERVER_AUTH: &str = "1.3.6.1.5.5.7.3.1";
const PROBE_URL: &str = "https://firestore.googleapis.com/";
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

fn path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("clipboard-sync").join(FILE))
}

/// Writes the file and points the library at it. Called at start, before any other thread exists.
/// If it cannot be written, the library keeps reading only the Windows store, as before.
pub fn install() {
    let Some(path) = path() else { return };
    if write().is_ok() {
        // SAFETY: no other thread runs yet, so none can read the environment while it changes.
        unsafe { std::env::set_var(ENV, path) };
    }
}

/// Rewrites the file with the roots Windows has now, which may have grown since the last time.
pub fn write() -> std::io::Result<()> {
    let path = path().ok_or_else(|| std::io::Error::other("LOCALAPPDATA is not set"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let pem: String = windows_roots()
        .iter()
        .map(Vec::as_slice)
        .chain(webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().map(|cert| cert.as_ref()))
        .map(to_pem)
        .collect();
    let new = path.with_extension("pem.new");
    std::fs::write(&new, pem)?;
    std::fs::rename(new, path)
}

/// Asks Windows to check Firestore's certificate: if it lacks the root, it downloads it, and the next `write` has it.
pub async fn ask_windows() {
    // reqwest checks certificates through Windows itself (rustls-platform-verifier), not through the file.
    if let Ok(client) = reqwest::Client::builder().timeout(PROBE_TIMEOUT).build() {
        let _ = client.head(PROBE_URL).send().await;
    }
}

fn windows_roots() -> Vec<Vec<u8>> {
    let Ok(store) = CertStore::open_current_user("ROOT") else { return Vec::new() };
    store
        .certs()
        .filter(|cert| cert.is_time_valid().unwrap_or(false))
        .filter(|cert| match cert.valid_uses() {
            Ok(ValidUses::All) => true,
            Ok(ValidUses::Oids(oids)) => oids.iter().any(|oid| oid == SERVER_AUTH),
            Err(_) => false,
        })
        .map(|cert| cert.to_der().to_vec())
        .collect()
}

fn to_pem(der: &[u8]) -> String {
    let base64 = BASE64.encode(der);
    let lines: Vec<&str> = base64.as_bytes().chunks(64).map(|line| std::str::from_utf8(line).unwrap_or_default()).collect();
    format!("-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_google_roots_and_the_windows_ones() {
        let windows = windows_roots();
        assert!(!windows.is_empty(), "this machine has roots");
        // What the connection library reads back from the file: every certificate, unchanged.
        let pem: String = windows.iter().map(Vec::as_slice).chain(webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().map(|c| c.as_ref())).map(to_pem).collect();
        let parsed: Vec<_> = rustls_pki_types::pem::PemObject::pem_slice_iter(pem.as_bytes())
            .collect::<Result<Vec<rustls_pki_types::CertificateDer>, _>>()
            .unwrap();
        assert_eq!(parsed.len(), windows.len() + webpki_root_certs::TLS_SERVER_ROOT_CERTS.len());
        assert_eq!(parsed[0].as_ref(), windows[0].as_slice());
        // GTS Root R1, which Google's certificates chain to.
        let mozilla = String::from_utf8_lossy(&webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().flat_map(|c| c.as_ref().to_vec()).collect::<Vec<u8>>()).into_owned();
        assert!(mozilla.contains("GTS Root R1"));
    }
}
