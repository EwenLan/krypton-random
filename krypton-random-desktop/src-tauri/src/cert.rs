use rcgen::{CertificateParams, DistinguishedName, DnType, Ia5String, KeyPair};
use std::fs;
use std::path::Path;

/// Default filename for the self-signed certificate (PEM format).
const CERT_FILENAME: &str = "cert.pem";

/// Default filename for the private key (PEM format).
const KEY_FILENAME: &str = "key.pem";

/// Holds the paths to the generated certificate and key files.
#[derive(Clone)]
pub struct CertPaths {
    pub cert_path: String,
    pub key_path: String,
}

/// Ensures a self-signed TLS certificate exists in the given directory.
///
/// If the certificate and key files already exist, they are reused.
/// Otherwise, a new self-signed certificate is generated and written to disk.
pub fn ensure_certificates(cert_dir: &Path) -> CertPaths {
    let cert_path = cert_dir.join(CERT_FILENAME);
    let key_path = cert_dir.join(KEY_FILENAME);

    if cert_path.exists() && key_path.exists() {
        return CertPaths {
            cert_path: cert_path.to_string_lossy().to_string(),
            key_path: key_path.to_string_lossy().to_string(),
        };
    }

    // Ensure the directory exists.
    fs::create_dir_all(cert_dir).expect("Failed to create certificate directory");

    // Generate a self-signed certificate valid for localhost and LAN IPs.
    let cert = generate_self_signed_cert();
    let key_pem = cert.key_pair.serialize_pem();
    let cert_pem = cert.cert.pem();

    fs::write(&cert_path, cert_pem).expect("Failed to write certificate file");
    fs::write(&key_path, key_pem).expect("Failed to write key file");

    CertPaths {
        cert_path: cert_path.to_string_lossy().to_string(),
        key_path: key_path.to_string_lossy().to_string(),
    }
}

/// Generated certificate container returned by rcgen.
struct GeneratedCert {
    cert: rcgen::Certificate,
    key_pair: KeyPair,
}

/// Generates a self-signed certificate using the rcgen crate.
///
/// The certificate is valid for "localhost" and "krypton-random" as subject
/// alternative names, covering common LAN access patterns.
fn generate_self_signed_cert() -> GeneratedCert {
    let mut params = CertificateParams::default();

    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "krypton-random");
    dn.push(DnType::OrganizationName, "Krypton Random");
    params.distinguished_name = dn;

    // Add subject alternative names.
    let localhost_name = Ia5String::try_from("localhost")
        .expect("'localhost' is a valid Ia5String");
    let kr_name = Ia5String::try_from("krypton-random.local")
        .expect("'krypton-random.local' is a valid Ia5String");
    params.subject_alt_names = vec![
        rcgen::SanType::DnsName(localhost_name),
        rcgen::SanType::DnsName(kr_name),
    ];

    let key_pair = KeyPair::generate().expect("Failed to generate key pair");
    let cert = params
        .self_signed(&key_pair)
        .expect("Failed to generate self-signed certificate");

    GeneratedCert { cert, key_pair }
}
