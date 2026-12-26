//! Streams in memory. What is written in one piece is read in one piece.

use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

/// Dropping it ends the stream.
pub struct Writer(Sender<Vec<u8>>);

pub struct Reader {
    pieces: Receiver<Vec<u8>>,
    /// The rest of the piece that is being read, last byte first.
    rest: Vec<u8>,
}

pub fn stream() -> (Writer, Reader) {
    let (sender, pieces) = mpsc::channel();
    let rest = Vec::new();
    (Writer(sender), Reader { pieces, rest })
}

/// What is written waits while the gate is shut.
pub struct Gated {
    pub to: Writer,
    pub gate: Arc<Gate>,
}

#[derive(Default)]
pub struct Gate {
    is_shut: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    pub fn shut(&self, is_shut: bool) {
        *self.is_shut.lock().unwrap() = is_shut;
        self.changed.notify_all();
    }
}

impl Write for Gated {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let is_shut = self.gate.is_shut.lock().unwrap();
        drop(self.gate.changed.wait_while(is_shut, |shut| *shut).unwrap());
        self.to.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let sent = self.0.send(bytes.to_vec());
        sent.map_err(|_| io::ErrorKind::BrokenPipe)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Read for Reader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        while self.rest.is_empty() {
            match self.pieces.recv() {
                Ok(piece) => self.rest = piece.into_iter().rev().collect(),
                Err(_) => return Ok(0),
            }
        }
        let length = buffer.len().min(self.rest.len());
        let left = self.rest.len() - length;
        for (place, byte) in buffer.iter_mut().zip(self.rest.drain(left..).rev()) {
            *place = byte;
        }
        Ok(length)
    }
}
