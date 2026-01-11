use std::fs;
use std::io;
use std::path::Path;

/// Applies the chmod operation.
///
/// - On Unix: Calls `set_mode` directly.
/// - On Windows: Checks if the user-write bit (0o200) is present.
///   If present, unsets the "Read-only" flag. If missing, sets "Read-only".
pub fn chmod(path: &Path, mode: u32) -> io::Result<()> {
    // 1. Get current file metadata
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();

    // 2. UNIX-SPECIFIC IMPLEMENTATION
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(mode);
    }

    // 3. WINDOWS-SPECIFIC IMPLEMENTATION
    #[cfg(windows)]
    {
        // Check if the 'User Write' bit (0o200) is set in the requested mode.
        // If mode is 755 (rwxr-xr-x), 7 is 111 binary, so write bit is TRUE.
        // If mode is 444 (r--r--r--), 4 is 100 binary, so write bit is FALSE.
        let is_write_bit_set = (mode & 0o200) != 0;

        // If the write bit is set, the file should NOT be read-only.
        permissions.set_readonly(!is_write_bit_set);
    }

    // 4. Save changes
    fs::set_permissions(path, permissions)
}

fn main() -> io::Result<()> {
    let path = Path::new("test_file.txt");
    
    // Create a dummy file
    if !path.exists() {
        fs::write(path, "Hello World")?;
    }

    // Example 1: Make it Writable (0o644 -> rw-r--r--)
    // Windows: Will uncheck "Read-only"
    // Unix: Will set 644
    println!("Setting to 644 (Writable)...");
    chmod(path, 0o644)?;
    
    // Verify
    let perms = fs::metadata(path)?.permissions();
    println!("Is read only? {}", perms.readonly());

    // Example 2: Make it Read-Only (0o444 -> r--r--r--)
    // Windows: Will check "Read-only"
    // Unix: Will set 444
    println!("Setting to 444 (Read Only)...");
    chmod(path, 0o444)?;
    
    println!("Is read only? {}", fs::metadata(path)?.permissions().readonly());

    Ok(())
}