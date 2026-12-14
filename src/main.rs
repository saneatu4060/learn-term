use portable_pty::{native_pty_system,PtySize};
fn main() -> anyhow::Result<()>{
    // Create a new pty
    let pty_system = native_pty_system();
    let pair = pty_system.openpty(PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    })?;    
    println!("PTY できた"); 
    Ok(())
}
