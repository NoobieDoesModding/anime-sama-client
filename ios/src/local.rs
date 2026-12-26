//! AVPlayer requests HLS over HTTP. Serve only the active episode on loopback.
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Mutex, mpsc},
    time::Duration,
};
use url::Url;

static ACTIVE: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

pub fn stop() {
    ACTIVE.lock().unwrap().take();
}

fn serve(stream: &mut TcpStream, dir: &Path, manifest: &str) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut request = String::new();
    let mut reader = BufReader::new(std::io::Read::take(&mut *stream, 16384));
    reader.read_line(&mut request)?;
    let mut words = request.split_whitespace();
    let method = words.next().unwrap_or("");
    let path = words.next().unwrap_or("").strip_prefix('/').unwrap_or("");
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
    }
    let segment = path.ends_with(".ts")
        && path.split_once('/').is_some_and(|(hash, part)| {
            hash.len() == 64
                && hash.bytes().all(|c| c.is_ascii_hexdigit())
                && part.trim_end_matches(".ts").parse::<usize>().is_ok()
        })
        && manifest.lines().any(|entry| entry == path);
    if !matches!(method, "GET" | "HEAD") || !(path == "index.m3u8" || segment) {
        return stream.write_all(
            b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        );
    }
    let mut file = std::fs::File::open(dir.join(path))?;
    let mime = if segment {
        "video/mp2t"
    } else {
        "application/vnd.apple.mpegurl"
    };
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        file.metadata()?.len()
    )?;
    if method == "GET" {
        io::copy(&mut file, stream)?;
    }
    Ok(())
}

pub fn start(index: PathBuf) -> io::Result<Url> {
    let manifest = std::fs::read_to_string(&index)?;
    let dir = index
        .parent()
        .ok_or_else(|| io::Error::other("Dossier absent"))?
        .to_owned();
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let url = Url::parse(&format!("http://{}/index.m3u8", listener.local_addr()?))
        .map_err(io::Error::other)?;
    let (tx, rx) = mpsc::channel();
    *ACTIVE.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        while let Err(mpsc::TryRecvError::Empty) = rx.try_recv() {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = serve(&mut stream, &dir, &manifest);
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(25))
                }
                Err(_) => break,
            }
        }
    });
    Ok(url)
}

#[test]
fn serves_only_the_active_playlist() {
    use std::io::Read;
    let dir = std::env::temp_dir().join(format!("anime-sama-ios-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("index.m3u8");
    std::fs::write(&path, "#EXTM3U\n#EXT-X-ENDLIST\n").unwrap();
    let url = start(path.clone()).unwrap();
    for (name, status) in [("index.m3u8", "200 OK"), ("../index.m3u8", "404 Not Found")] {
        let mut client = TcpStream::connect(("127.0.0.1", url.port().unwrap())).unwrap();
        write!(client, "GET /{name} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut answer = String::new();
        client.read_to_string(&mut answer).unwrap();
        assert!(answer.contains(status));
    }
    stop();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
