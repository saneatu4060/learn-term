use portable_pty::{native_pty_system,PtySize,CommandBuilder};
use std::io::{Write,Read};
use vt100::Parser;
fn main() -> anyhow::Result<()>{
    // Create a new pty
    let pty_system = native_pty_system();
    let pair = pty_system.openpty(PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    })?;    
    let bash = CommandBuilder::new("bash");
    let mut child = pair.slave.spawn_command(bash)?;
    drop(pair.slave);
    let mut writer = pair.master.take_writer()?;
    writer.write_all(b"ls\r")?;
    writer.write_all(b"exit\r")?;
    let mut reader = pair.master.try_clone_reader()?;
    let mut buf = [0u8; 1024];
    let mut parser = Parser::new(24, 80, 0);
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => parser.process(&buf[..n]),
            Err(_) => break,
        }
    }
    let screen = parser.screen();
    println!("{}", screen.contents());
    child.wait()?;
    Ok(())
}
