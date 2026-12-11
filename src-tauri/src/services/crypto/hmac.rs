use std::fs::File;
use std::io::Read;

use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use md5::Md5;
use sha1::Sha1;
use sha2::{Sha256, Sha512};

use super::{Algorithm, Encoding};

type HmacMd5 = Hmac<Md5>;
type HmacSha1 = Hmac<Sha1>;
type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

pub fn hmac_text(
    input: &str,
    key: &str,
    algorithm: &str,
    encoding: &str,
) -> Result<String, String> {
    let algorithm = Algorithm::parse(algorithm)?;
    let encoding = Encoding::parse(encoding)?;
    ensure_key(key)?;

    Ok(encoding.encode(&hmac_bytes(algorithm, key.as_bytes(), input.as_bytes())?))
}

pub fn hmac_file(path: &str, key: &str, algorithm: &str, encoding: &str) -> Result<String, String> {
    let algorithm = Algorithm::parse(algorithm)?;
    let encoding = Encoding::parse(encoding)?;
    ensure_key(key)?;
    let file = File::open(path).map_err(|error| format!("Could not open the file: {error}"))?;

    Ok(encoding.encode(&hmac_reader(algorithm, key.as_bytes(), file)?))
}

fn ensure_key(key: &str) -> Result<(), String> {
    if key.is_empty() {
        return Err("Enter a secret key.".to_string());
    }

    Ok(())
}

fn hmac_bytes(algorithm: Algorithm, key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    match algorithm {
        Algorithm::Md5 => hmac_data::<HmacMd5>(key, data),
        Algorithm::Sha1 => hmac_data::<HmacSha1>(key, data),
        Algorithm::Sha256 => hmac_data::<HmacSha256>(key, data),
        Algorithm::Sha512 => hmac_data::<HmacSha512>(key, data),
    }
}

fn hmac_reader<R: Read>(algorithm: Algorithm, key: &[u8], reader: R) -> Result<Vec<u8>, String> {
    match algorithm {
        Algorithm::Md5 => hmac_stream::<HmacMd5, R>(key, reader),
        Algorithm::Sha1 => hmac_stream::<HmacSha1, R>(key, reader),
        Algorithm::Sha256 => hmac_stream::<HmacSha256, R>(key, reader),
        Algorithm::Sha512 => hmac_stream::<HmacSha512, R>(key, reader),
    }
}

fn hmac_data<M: Mac + KeyInit>(key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    let mut mac = <M as KeyInit>::new_from_slice(key)
        .map_err(|_| "Could not initialize HMAC with this key.".to_string())?;
    mac.update(data);

    Ok(mac.finalize().into_bytes().to_vec())
}

fn hmac_stream<M: Mac + KeyInit, R: Read>(key: &[u8], mut reader: R) -> Result<Vec<u8>, String> {
    let mut mac = <M as KeyInit>::new_from_slice(key)
        .map_err(|_| "Could not initialize HMAC with this key.".to_string())?;
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("Could not read the file: {error}"))?;

        if read == 0 {
            break;
        }

        mac.update(&buffer[..read]);
    }

    Ok(mac.finalize().into_bytes().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_rfc_4231_vectors() {
        let key = "Jefe";
        let data = "what do ya want for nothing?";

        assert_eq!(
            hmac_text(data, key, "md5", "hex").unwrap(),
            "750c783e6ab0b503eaa86e310a5db738"
        );
        assert_eq!(
            hmac_text(data, key, "sha1", "hex").unwrap(),
            "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79"
        );
        assert_eq!(
            hmac_text(data, key, "sha256", "hex").unwrap(),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            hmac_text(data, key, "sha512", "hex").unwrap(),
            "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea2505549758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737"
        );
    }

    #[test]
    fn supports_base64_output() {
        let encoded =
            hmac_text("what do ya want for nothing?", "Jefe", "sha256", "base64").unwrap();

        assert_eq!(encoded, "W9zBRr9gdU5qBCQmCJV1x1oAPwidJzmDnexYuWTsOEM=");
    }

    #[test]
    fn hashes_readers_and_text_identically() {
        let from_reader =
            hmac_stream::<HmacSha256, _>(b"Jefe", &b"what do ya want for nothing?"[..]).unwrap();
        let from_text =
            hmac_bytes(Algorithm::Sha256, b"Jefe", b"what do ya want for nothing?").unwrap();

        assert_eq!(from_reader, from_text);
    }

    #[test]
    fn hashes_a_file() {
        let path = std::env::temp_dir().join(format!(
            "tsuru-hmac-{}-{}.txt",
            std::process::id(),
            "rfc4231"
        ));
        std::fs::write(&path, b"what do ya want for nothing?").unwrap();

        let result = hmac_file(path.to_str().unwrap(), "Jefe", "sha256", "hex").unwrap();

        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            result,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn rejects_empty_keys() {
        let error = hmac_text("data", "", "sha256", "hex").unwrap_err();

        assert!(error.contains("secret key"));
    }

    #[test]
    fn rejects_unknown_algorithm() {
        let error = hmac_text("data", "key", "crc32", "hex").unwrap_err();

        assert!(error.contains("Unsupported hash algorithm"));
    }

    #[test]
    fn rejects_missing_file() {
        let error = hmac_file("/definitely/not/a/tsuru/file", "key", "sha256", "hex").unwrap_err();

        assert!(error.contains("Could not open the file"));
    }
}
