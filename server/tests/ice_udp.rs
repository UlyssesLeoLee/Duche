//! UDP input is bound to the authenticated TCP seat token and monotonic sequence.
use std::{io::{self, BufReader}, net::{TcpListener, TcpStream, UdpSocket}, process::{Command, Child, Stdio}, time::{Duration, Instant}};
use nemesis_core::{
    ice::{Input, Role, V},
    ice_net::{Request, Reply, UdpInput, VERSION, MAX_REPLY, read_frame, write_frame},
};
struct Guard(Child);
impl Drop for Guard { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn snapshot(writer: &mut TcpStream, reader: &mut BufReader<TcpStream>) -> Reply {
    write_frame(writer, &Request::Snapshot).unwrap();
    serde_json::from_slice(&read_frame(reader, MAX_REPLY).unwrap().unwrap()).unwrap()
}

#[test]
fn udp_requires_session_token_and_rejects_replayed_sequence() -> io::Result<()> {
    let tcp_probe = TcpListener::bind("127.0.0.1:0")?;
    let tcp_addr = tcp_probe.local_addr()?.to_string();
    drop(tcp_probe);
    let udp_probe = UdpSocket::bind("127.0.0.1:0")?;
    let udp_addr = udp_probe.local_addr()?;
    drop(udp_probe);
    let database = std::env::temp_dir().join(format!("duche-udp-test-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&database);
    let _server = Guard(Command::new(env!("CARGO_BIN_EXE_ice-server"))
        .arg(&tcp_addr)
        .env("DUCHE_RANK_DB", &database)
        .env("DUCHE_MCP_ENABLED", "0")
        .env("DUCHE_ICE_UDP_BIND", udp_addr.to_string())
        .env("DUCHE_ICE_UDP_ENABLED", "1")
        .env_remove("DUCHE_AI_BASE_URL")
        .env_remove("DUCHE_AI_API_KEY")
        .stdout(Stdio::null())
        .spawn()?);

    let started = Instant::now();
    let mut writer = loop {
        match TcpStream::connect(&tcp_addr) {
            Ok(stream) => break stream,
            Err(error) => {
                if started.elapsed() > Duration::from_secs(5) { return Err(error); }
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    };
    writer.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut reader = BufReader::new(writer.try_clone()?);
    write_frame(&mut writer, &Request::Join {
        version: VERSION, role: Role::Ares, room: None, resume: None,
        account: None, ranked: false, ticket: None
    })?;
    let joined: Reply = serde_json::from_slice(&read_frame(&mut reader, MAX_REPLY)?.unwrap()).map_err(io::Error::other)?;
    let (room, slot, token) = match joined {
        Reply::Joined { room, slot, token, .. } => (room, slot, token),
        _ => return Err(io::Error::other("TCP join failed")),
    };
    let udp = UdpSocket::bind("127.0.0.1:0")?;
    let send = |sequence: u64, supplied_token: &str| {
        let packet = UdpInput {
            version: VERSION, room, slot, token: supplied_token.to_owned(), seq: sequence,
            input: Input { drive: V::new(0.4, 0.1), ..Default::default() }
        };
        udp.send_to(&serde_json::to_vec(&packet).unwrap(), udp_addr).unwrap();
    };

    send(1, "forged-session-token");
    std::thread::sleep(Duration::from_millis(40));
    match snapshot(&mut writer, &mut reader) {
        Reply::Snapshot { ack, .. } => assert_eq!(ack, 0, "forged UDP token must not advance input sequence"),
        _ => return Err(io::Error::other("missing snapshot after forged UDP input")),
    }

    send(1, &token);
    std::thread::sleep(Duration::from_millis(40));
    match snapshot(&mut writer, &mut reader) {
        Reply::Snapshot { ack, .. } => assert_eq!(ack, 1),
        _ => return Err(io::Error::other("missing snapshot after authenticated UDP input")),
    }

    send(1, &token);
    std::thread::sleep(Duration::from_millis(30));
    match snapshot(&mut writer, &mut reader) {
        Reply::Snapshot { ack, .. } => assert_eq!(ack, 1, "replayed UDP sequence must be ignored"),
        _ => return Err(io::Error::other("missing replay-check snapshot")),
    }

    send(2, &token);
    std::thread::sleep(Duration::from_millis(40));
    match snapshot(&mut writer, &mut reader) {
        Reply::Snapshot { ack, .. } => assert_eq!(ack, 2),
        _ => return Err(io::Error::other("missing snapshot after next UDP sequence")),
    }
    let _ = std::fs::remove_file(database);
    Ok(())
}
