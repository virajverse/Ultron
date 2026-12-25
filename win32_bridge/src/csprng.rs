//! Real OS CSPRNG bytes via Windows `BCryptGenRandom` (zero weak PRNGs!).

#[cfg(windows)]
pub fn csprng_bytes(out: &mut [u8]) -> Result<(), String> {
    use windows::Win32::Security::Cryptography::{
        BCRYPT_ALG_HANDLE, BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
    };
    let status = unsafe {
        BCryptGenRandom(
            Some(BCRYPT_ALG_HANDLE::default()),
            out,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status.is_ok() {
        Ok(())
    } else {
        Err(format!("BCryptGenRandom failed: {:?}", status))
    }
}

#[cfg(windows)]
pub fn csprng_secret_hex_32() -> Result<String, String> {
    let mut buf = [0u8; 32];
    csprng_bytes(&mut buf)?;
    Ok(ultron_connector::wire::encode_hex_lower(&buf))
}
