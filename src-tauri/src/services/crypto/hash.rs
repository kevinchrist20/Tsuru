use std::fs::File;
use std::io::Read;

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

use super::{Algorithm, Encoding};

pub fn hash_text(input: &str, algorithm: &str, encoding: &str) -> Result<String, String> {
    let algorithm = Algorithm::parse(algorithm)?;
    let encoding = Encoding::parse(encoding)?;

    Ok(encoding.encode(&hash_bytes(algorithm, input.as_bytes())))
}

pub fn hash_file(path: &str, algorithm: &str, encoding: &str) -> Result<String, String> {
    let algorithm = Algorithm::parse(algorithm)?;
    let encoding = Encoding::parse(encoding)?;
    let file = File::open(path).map_err(|error| format!("Could not open the file: {error}"))?;

    Ok(encoding.encode(&hash_reader(algorithm, file)?))
}

fn hash_bytes(algorithm: Algorithm, bytes: &[u8]) -> Vec<u8> {
    match algorithm {
        Algorithm::Md5 => Md5::digest(bytes).to_vec(),
        Algorithm::Sha1 => Sha1::digest(bytes).to_vec(),
        Algorithm::Sha256 => Sha256::digest(bytes).to_vec(),
        Algorithm::Sha512 => Sha512::digest(bytes).to_vec(),
    }
}

fn hash_reader<R: Read>(algorithm: Algorithm, reader: R) -> Result<Vec<u8>, String> {
    match algorithm {
        Algorithm::Md5 => digest_reader::<Md5, R>(reader),
        Algorithm::Sha1 => digest_reader::<Sha1, R>(reader),
        Algorithm::Sha256 => digest_reader::<Sha256, R>(reader),
        Algorithm::Sha512 => digest_reader::<Sha512, R>(reader),
    }
}

fn digest_reader<D: Digest, R: Read>(mut reader: R) -> Result<Vec<u8>, String> {
    let mut hasher = D::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("Could not read the file: {error}"))?;

        if read == 0 {
            break;
        }

        hasher.update(&buffer[..read]);
    }

    Ok(hasher.finalize().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_known_vectors_in_hex() {
        assert_eq!(
            hash_text("abc", "md5", "hex").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            hash_text("abc", "sha1", "hex").unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            hash_text("abc", "sha256", "hex").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hash_text("abc", "sha512", "hex").unwrap(),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
    }

    #[test]
    fn hashes_empty_input() {
        assert_eq!(
            hash_text("", "md5", "hex").unwrap(),
            "d41d8cd98f00b204e9800998ecf8427e"
        );
        assert_eq!(
            hash_text("", "sha256", "hex").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn supports_base64_output() {
        assert_eq!(
            hash_text("abc", "md5", "base64").unwrap(),
            "kAFQmDzST7DWlj99KOF/cg=="
        );
        assert_eq!(
            hash_text("abc", "sha256", "base64").unwrap(),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
    }

    #[test]
    fn accepts_algorithm_aliases_and_case() {
        assert_eq!(
            hash_text("abc", "SHA-256", "HEX").unwrap(),
            hash_text("abc", "sha256", "hex").unwrap()
        );
    }

    #[test]
    fn hashes_readers_and_text_identically() {
        let from_reader = hash_reader(Algorithm::Sha256, &b"abc"[..]).unwrap();
        let from_text = hash_bytes(Algorithm::Sha256, b"abc");

        assert_eq!(from_reader, from_text);
    }

    #[test]
    fn hashes_a_file() {
        let path =
            std::env::temp_dir().join(format!("tsuru-hash-{}-{}.txt", std::process::id(), "abc"));
        std::fs::write(&path, b"abc").unwrap();

        let result = hash_file(path.to_str().unwrap(), "sha256", "hex").unwrap();

        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            result,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rejects_unknown_algorithm() {
        let error = hash_text("abc", "crc32", "hex").unwrap_err();

        assert!(error.contains("Unsupported hash algorithm"));
    }

    #[test]
    fn rejects_unknown_encoding() {
        let error = hash_text("abc", "sha256", "raw").unwrap_err();

        assert!(error.contains("Unsupported output encoding"));
    }

    #[test]
    fn rejects_missing_file() {
        let error = hash_file("/definitely/not/a/tsuru/file", "sha256", "hex").unwrap_err();

        assert!(error.contains("Could not open the file"));
    }
}
