use base64::{Engine as _, engine::general_purpose};
use aes::Aes256;
use cbc::{Decryptor, cipher::BlockDecryptMut, cipher::KeyInit};
use sha2::{Sha256, Digest};

const SECRET_KEY: &str = "NlN57G7OEBZRvSaL";
const XOR_KEY: &str = "PZH83QL";
const SHIFT: u8 = 5;

pub struct Encryption;

impl Encryption {
    /// Decrypt response using the same algorithm as Python version
    pub fn decrypt_response(obfuscated_encrypted_data: &str) -> Result<String, String> {
        // Step 1: Reverse obfuscation
        let deobfuscated = Self::deobfuscate(obfuscated_encrypted_data)?;
        
        // Step 2: Decrypt AES
        let decrypted = Self::decrypt_aes(&deobfuscated)?;
        
        Ok(decrypted)
    }
    
    fn deobfuscate(obfuscated_data: &str) -> Result<String, String> {
        // Step 1: Base64 decode
        let decoded_bytes = general_purpose::STANDARD
            .decode(obfuscated_data)
            .map_err(|e| format!("Base64 decode error: {}", e))?;
        
        let decoded_str = String::from_utf8(decoded_bytes)
            .map_err(|e| format!("UTF-8 decode error: {}", e))?;
        
        // Step 2: Reverse XOR
        let xor_reversed: String = decoded_str
            .chars()
            .enumerate()
            .map(|(i, c)| {
                let key_char = XOR_KEY.as_bytes()[i % XOR_KEY.len()];
                (c as u8 ^ key_char) as char
            })
            .collect();
        
        // Step 3: Reverse character shift
        let reversed_shifted: String = xor_reversed
            .chars()
            .map(|c| {
                let val = (c as u8).wrapping_sub(SHIFT);
                val as char
            })
            .collect();
        
        Ok(reversed_shifted)
    }
    
    fn decrypt_aes(encrypted_data: &str) -> Result<String, String> {
        // Decode base64
        let mut ciphertext = general_purpose::STANDARD
            .decode(encrypted_data)
            .map_err(|e| format!("Base64 decode error: {}", e))?;
        
        // Use SECRET_KEY directly as key (16 bytes) and IV (same as Python)
        let key_bytes = SECRET_KEY.as_bytes();
        let key = if key_bytes.len() >= 32 {
            key_bytes[..32].to_vec()
        } else {
            // Pad or hash to 32 bytes
            let mut hasher = Sha256::new();
            hasher.update(key_bytes);
            hasher.finalize().to_vec()
        };
        
        // Use first 16 bytes as IV (same as key in Python version)
        let iv = &key[..16];
        
        // Decrypt using AES-256-CBC
        let decryptor = Decryptor::<Aes256>::new_from_slices(&key, iv)
            .map_err(|e| format!("Decryptor init error: {}", e))?;
        
        // Decrypt
        let decrypted = decryptor
            .decrypt_padded_mut::<cbc::cipher::block_padding::Pkcs7>(&mut ciphertext)
            .map_err(|e| format!("Decryption error: {}", e))?;
        
        String::from_utf8(decrypted.to_vec())
            .map_err(|e| format!("UTF-8 decode error: {}", e))
    }
}

