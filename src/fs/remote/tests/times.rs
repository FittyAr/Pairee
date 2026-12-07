//! Keeping the modification time of an upload where the protocol allows:
//! FTP with the command its server lists in `FEAT`, WebDAV with
//! `PROPPATCH`. libunftp and dav-server set no times, so these run against
//! small scripted servers on 127.0.0.1 that log what they are sent.

use crate::fs::vfs::Vfs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// 2021-02-03 04:05:06 UTC.
fn stamp() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_612_325_106)
}

type Log = Arc<Mutex<Vec<String>>>;

/// An FTP control connection that logs in anyone, lists `features` in
/// `FEAT` and accepts any other command (`200`, `213` for `MFMT`).
fn ftp_server(features: &'static [&'static str]) -> (String, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let log: Log = Arc::default();
    let seen = Arc::clone(&log);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let seen = Arc::clone(&seen);
            std::thread::spawn(move || serve_ftp(stream, features, &seen));
        }
    });
    (format!("ftp://me:pw@{addr}/"), log)
}

fn serve_ftp(stream: TcpStream, features: &[&str], log: &Log) {
    let mut out = stream.try_clone().unwrap();
    let mut reply = |text: &str| out.write_all(format!("{text}\r\n").as_bytes());
    let _ = reply("220 scripted");
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { return };
        log.lock().unwrap().push(line.clone());
        let verb = line
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        let answer = match verb.as_str() {
            "USER" => "331 password".to_string(),
            "PASS" => "230 in".to_string(),
            "FEAT" if features.is_empty() => "500 unknown".to_string(),
            "FEAT" => {
                let lines: Vec<String> = features.iter().map(|f| format!(" {f}")).collect();
                format!("211-Features:\r\n{}\r\n211 End", lines.join("\r\n"))
            }
            "MFMT" => "213 Modify=20210203040506; file".to_string(),
            "QUIT" => {
                let _ = reply("221 bye");
                return;
            }
            _ => "200 ok".to_string(),
        };
        if reply(&answer).is_err() {
            return;
        }
    }
}

fn ftp_commands(log: &Log, verb: &str) -> Vec<String> {
    log.lock()
        .unwrap()
        .iter()
        .filter(|line| line.to_ascii_uppercase().starts_with(verb))
        .cloned()
        .collect()
}

fn ftp(url: &str) -> crate::fs::remote::FtpVfs {
    crate::fs::remote::FtpVfs::open(&url::Url::parse(url).unwrap(), false).unwrap()
}

#[test]
fn ftp_sets_times_with_mfmt_when_feat_lists_it() {
    let (url, log) = ftp_server(&["SIZE", "MFMT", "SITE UTIME"]);
    let vfs = ftp(&url);
    vfs.set_metadata(Path::new("/a.txt"), Some(stamp()), None)
        .unwrap();
    vfs.set_metadata(Path::new("/b.txt"), Some(stamp()), None)
        .unwrap();
    assert_eq!(
        ftp_commands(&log, "MFMT"),
        ["MFMT 20210203040506 /a.txt", "MFMT 20210203040506 /b.txt"]
    );
    assert_eq!(ftp_commands(&log, "FEAT").len(), 1, "FEAT asked once");
}

#[test]
fn ftp_falls_back_to_site_utime() {
    let (url, log) = ftp_server(&["SIZE", "SITE UTIME"]);
    ftp(&url)
        .set_metadata(Path::new("/a b.txt"), Some(stamp()), None)
        .unwrap();
    assert_eq!(
        ftp_commands(&log, "SITE UTIME"),
        ["SITE UTIME /a b.txt 20210203040506 20210203040506 20210203040506 UTC"]
    );
    assert!(ftp_commands(&log, "MFMT").is_empty());
}

/// A server that lists neither (vsftpd) is not sent a command it would
/// refuse; the mode is still set and the time reported as unsupported.
#[test]
fn ftp_without_a_time_command_says_so_and_still_sets_the_mode() {
    let (url, log) = ftp_server(&["SIZE", "MDTM"]);
    let err = ftp(&url)
        .set_metadata(Path::new("/a.txt"), Some(stamp()), Some(0o640))
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert!(ftp_commands(&log, "MFMT").is_empty());
    assert!(ftp_commands(&log, "SITE UTIME").is_empty());
    assert_eq!(ftp_commands(&log, "SITE CHMOD"), ["SITE CHMOD 640 /a.txt"]);
}

/// How the scripted WebDAV server answers a `PROPPATCH` of a property.
#[derive(Clone, Copy)]
enum Dav {
    /// Sets `getlastmodified` (some servers do).
    Getlastmodified,
    /// Refuses it but takes `lastmodified` (Nextcloud, ownCloud).
    Lastmodified,
    /// Refuses both (Apache `mod_dav`).
    Neither,
}

/// A WebDAV server whose root is an empty folder, answering `PROPPATCH`
/// as `dav` says and logging each request's method and body.
fn dav_server(dav: Dav) -> (String, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let log: Log = Arc::default();
    let seen = Arc::clone(&log);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let seen = Arc::clone(&seen);
            std::thread::spawn(move || serve_dav(stream, dav, &seen));
        }
    });
    (format!("webdav://{addr}/"), log)
}

fn serve_dav(stream: TcpStream, dav: Dav, log: &Log) {
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    loop {
        let mut head = String::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            if line == "\r\n" {
                break;
            }
            head.push_str(&line);
        }
        let length = head
            .lines()
            .find_map(|l| {
                let (name, value) = l.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())?
            })
            .unwrap_or(0);
        let mut body = vec![0; length];
        if reader.read_exact(&mut body).is_err() {
            return;
        }
        let body = String::from_utf8_lossy(&body).into_owned();
        let method = head.split(' ').next().unwrap_or_default().to_string();
        log.lock().unwrap().push(format!("{method} {body}"));
        let status = |ok: bool| {
            if ok {
                "HTTP/1.1 200 OK"
            } else {
                "HTTP/1.1 403 Forbidden"
            }
        };
        let xml = match method.as_str() {
            "PROPFIND" => r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>/</d:href>
<d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop>
<d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
                .to_string(),
            "PROPPATCH" => {
                let ok = match dav {
                    Dav::Getlastmodified => body.contains("getlastmodified"),
                    Dav::Lastmodified => body.contains(":lastmodified>"),
                    Dav::Neither => false,
                };
                format!(
                    r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>/a.txt</d:href>
<d:propstat><d:prop/><d:status>{}</d:status></d:propstat></d:response></d:multistatus>"#,
                    status(ok)
                )
            }
            _ => String::new(),
        };
        let reply = format!(
            "HTTP/1.1 207 Multi-Status\r\nContent-Type: application/xml\r\nContent-Length: {}\r\n\r\n{xml}",
            xml.len()
        );
        if out.write_all(reply.as_bytes()).is_err() {
            return;
        }
    }
}

fn dav_proppatches(log: &Log) -> Vec<String> {
    log.lock()
        .unwrap()
        .iter()
        .filter(|l| l.starts_with("PROPPATCH"))
        .cloned()
        .collect()
}

#[test]
fn webdav_sets_getlastmodified_where_the_server_allows() {
    let (url, log) = dav_server(Dav::Getlastmodified);
    let remote = crate::fs::remote::connect(&url).unwrap();
    remote
        .vfs
        .set_metadata(Path::new("/a.txt"), Some(stamp()), None)
        .unwrap();
    let sent = dav_proppatches(&log);
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].contains("<D:getlastmodified>Wed, 03 Feb 2021 04:05:06 GMT</D:getlastmodified>"),
        "{sent:?}"
    );
}

#[test]
fn webdav_falls_back_to_lastmodified_and_reports_a_server_that_takes_neither() {
    let (url, log) = dav_server(Dav::Lastmodified);
    let remote = crate::fs::remote::connect(&url).unwrap();
    remote
        .vfs
        .set_metadata(Path::new("/a.txt"), Some(stamp()), None)
        .unwrap();
    let sent = dav_proppatches(&log);
    assert_eq!(sent.len(), 2);
    assert!(
        sent[1].contains("<D:lastmodified>1612325106</D:lastmodified>"),
        "{sent:?}"
    );

    remote
        .vfs
        .set_metadata(Path::new("/b.txt"), Some(stamp()), None)
        .unwrap();
    assert_eq!(
        dav_proppatches(&log).len(),
        3,
        "only lastmodified the next time"
    );

    // A server that takes neither is asked once, not for every file.
    let (url, log) = dav_server(Dav::Neither);
    let remote = crate::fs::remote::connect(&url).unwrap();
    for name in ["/a.txt", "/b.txt"] {
        let err = remote
            .vfs
            .set_metadata(Path::new(name), Some(stamp()), None)
            .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    }
    assert_eq!(dav_proppatches(&log).len(), 2);
}
