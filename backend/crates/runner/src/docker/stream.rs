//! What goes into a command and what comes out of it.

use std::io;

use hyper::upgrade::Upgraded;
use hyper_util::rt::TokioIo;
use katalab_core::check::File;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

/// The command that first puts the files into the working directory, and the archive that it
/// reads.
pub fn with_files(args: &[String], files: &[File]) -> io::Result<(Vec<String>, Option<Vec<u8>>)> {
    if files.is_empty() {
        return Ok((args.to_vec(), None));
    }
    let unpack = [
        "sh",
        "-c",
        r#"tar -xf - --no-same-owner && exec "$@""#,
        "sh",
    ];
    let args = unpack
        .into_iter()
        .map(str::to_owned)
        .chain(args.iter().cloned());
    let mut archive = tar::Builder::new(Vec::new());
    for file in files {
        let mut header = tar::Header::new_ustar();
        header.set_mode(0o644);
        header.set_uid(0);
        header.set_gid(0);
        header.set_size(file.text.len() as u64);
        archive.append_data(&mut header, &file.name, file.text.as_bytes())?;
    }
    Ok((args.collect(), Some(archive.into_inner()?)))
}

/// Writes the input and reads the output until it ends.
pub async fn talk(
    stream: TokioIo<Upgraded>,
    stdin: Option<Vec<u8>>,
    out: &mut Limited,
) -> io::Result<()> {
    let (from, mut to) = tokio::io::split(stream);
    let write = async {
        if let Some(stdin) = stdin {
            // A command that does not read it will say so itself.
            let _ = to.write_all(&stdin).await;
            let _ = to.shutdown().await;
        }
        std::future::pending::<()>().await;
    };
    let mut from = BufReader::new(from);
    tokio::select! {
        ended = demultiplex(&mut from, out) => ended,
        () = write => Ok(()),
    }
}

/// Takes the output and the errors out of the one stream in which Docker sends both: each
/// piece has a head of eight bytes, which say where it was written and how long it is.
async fn demultiplex(from: &mut (impl AsyncBufRead + Unpin), out: &mut Limited) -> io::Result<()> {
    loop {
        let mut head = [0; 8];
        match from.read_exact(&mut head).await {
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            read => read?,
        };
        let [kind, _, _, _, size @ ..] = head;
        let size = u32::from_be_bytes(size);
        if kind == 3 {
            let mut said = Vec::new();
            from.take(size.min(4 << 10).into())
                .read_to_end(&mut said)
                .await?;
            let said = String::from_utf8_lossy(&said);
            return Err(io::Error::other(format!(
                "error from daemon in stream: {said}"
            )));
        }
        if kind > 3 {
            return Err(io::Error::other(format!("unrecognized stream: {kind}")));
        }
        let mut left = size as usize;
        while left > 0 {
            let piece = from.fill_buf().await?;
            if piece.is_empty() {
                return Ok(());
            }
            let n = piece.len().min(left);
            out.keep(&piece[..n])?;
            from.consume(n);
            left -= n;
        }
    }
}

/// Keeps the first bytes and fails after them.
pub struct Limited {
    pub kept: Vec<u8>,
    max: usize,
    /// There was more.
    pub over: bool,
}

impl Limited {
    pub fn new(max: usize) -> Limited {
        Limited {
            kept: Vec::new(),
            max,
            over: false,
        }
    }

    fn keep(&mut self, piece: &[u8]) -> io::Result<()> {
        let room = self.max - self.kept.len();
        if piece.len() > room {
            self.kept.extend_from_slice(&piece[..room]);
            self.over = true;
            return Err(io::Error::other("too much output"));
        }
        self.kept.extend_from_slice(piece);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(kind: u8, text: &[u8]) -> Vec<u8> {
        let size = u32::try_from(text.len()).unwrap().to_be_bytes();
        [&[kind, 0, 0, 0][..], &size, text].concat()
    }

    /// Returns what was kept, whether there was more, and the error.
    async fn read(stream: &[u8], max: usize) -> (String, bool, String) {
        let mut out = Limited::new(max);
        // A few bytes at a time, so that no piece comes whole.
        let ended = demultiplex(&mut BufReader::with_capacity(3, stream), &mut out).await;
        let why = ended.err().map(|e| e.to_string()).unwrap_or_default();
        (String::from_utf8(out.kept).unwrap(), out.over, why)
    }

    #[tokio::test]
    async fn output_and_errors_come_in_their_order() {
        let stream = [
            piece(1, b"one "),
            piece(2, b"two "),
            piece(1, b""),
            piece(0, b"three"),
        ]
        .concat();
        let all = ("one two three".to_owned(), false, String::new());
        assert_eq!(read(&stream, 13).await, all);
        assert_eq!(read(&stream, 1 << 20).await, all);
        let cut = (
            "one two thre".to_owned(),
            true,
            "too much output".to_owned(),
        );
        assert_eq!(read(&stream, 12).await, cut);
        assert_eq!(read(&piece(1, b"x"), 0).await.0, "");
        assert!(read(&piece(1, b"x"), 0).await.1);
        // It may end anywhere.
        assert_eq!(read(&stream[..5], 99).await.0, "");
        assert_eq!(read(b"", 99).await, (String::new(), false, String::new()));
    }

    #[tokio::test]
    async fn a_stream_that_says_no() {
        let (_, over, why) = read(&piece(3, b"gone"), 99).await;
        assert!(!over && why == "error from daemon in stream: gone", "{why}");
        let (_, _, why) = read(&piece(7, b"x"), 99).await;
        assert_eq!(why, "unrecognized stream: 7");
    }

    #[test]
    fn files_go_in_first() {
        let args = vec!["./program".to_owned()];
        let (alone, stdin) = with_files(&args, &[]).unwrap();
        assert!(alone == args && stdin.is_none());
        let file = |name: &str, text: &str| File {
            name: name.into(),
            text: text.into(),
        };
        let files = [file("exercise.c", "int main;"), file("a.txt", "")];
        let (with, stdin) = with_files(&args, &files).unwrap();
        assert_eq!(with[..2], ["sh", "-c"]);
        assert_eq!(with[3..], ["sh", "./program"]);
        let stdin = stdin.unwrap();
        let mut archive = tar::Archive::new(&stdin[..]);
        let names: Vec<String> = archive
            .entries()
            .unwrap()
            .map(|e| e.unwrap().path().unwrap().display().to_string())
            .collect();
        assert_eq!(names, ["exercise.c", "a.txt"]);
    }
}
