use anyhow::Result;
use tokio::sync::mpsc::Sender;
use std::io::stdin;

/// Reads user input line by line and sends it to the channel
pub fn input_loop(line_tx: Sender<String>) -> Result<()> {
    let mut buffer = String::new();
    let stdin = stdin();

    loop {
        stdin.read_line(&mut buffer)?;          // read one line
        line_tx.blocking_send(buffer.clone())?; // send to the channel
        buffer.clear();
    }
}