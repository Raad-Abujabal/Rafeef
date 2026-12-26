//! Local provisioning helper for the user's explicitly selected converter.
use sha2::{Digest, Sha256};
use std::{env, fs::File, io::{self, Read}, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 4 { return Err("expected tools directory, ffmpeg and ffprobe".into()); }
    let dir = PathBuf::from(&args[1]).join("audio-converter");
    if dir.exists() { return Err("audio converter directory already exists".into()); }
    let sources = [(&args[2], "ffmpeg.exe", "05f4251bce9293c2ab492cb17ca7724a0ffd0d06c881ba2ee83b82a89c2fc740"), (&args[3], "ffprobe.exe", "d38f473972db11e21b647a2614b75e3c19b612943fa8574589dcc4c306851a67")];
    for (source, _, expected) in &sources {
        let mut file = File::open(source)?;
        let mut hash = Sha256::new();
        let mut buffer = [0u8; 65536];
        loop { let n = file.read(&mut buffer)?; if n == 0 { break; } hash.update(&buffer[..n]); }
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if actual != *expected { return Err("converter hash mismatch".into()); }
    }
    zajil_platform::fs::private_dir(&dir)?;
    for (source, name, _) in sources {
        let mut input = File::open(source)?;
        let mut output = zajil_platform::fs::create_private(&dir.join(name))?;
        io::copy(&mut input, &mut output)?;
        output.sync_all()?;
        zajil_platform::fs::make_executable(&output)?;
    }
    println!("Audio converter prepared in {}", dir.display());
    Ok(())
}
