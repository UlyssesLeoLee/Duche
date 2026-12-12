use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

static TICKS_TOTAL: AtomicU64 = AtomicU64::new(0);
static TICK_LAST_NS: AtomicU64 = AtomicU64::new(0);
static TICK_MAX_NS: AtomicU64 = AtomicU64::new(0);
static TICK_OVERRUNS: AtomicU64 = AtomicU64::new(0);
static ACTIVE_ROOMS: AtomicU64 = AtomicU64::new(0);
static CONNECTED_PLAYERS: AtomicU64 = AtomicU64::new(0);
static UDP_ACCEPTED: AtomicU64 = AtomicU64::new(0);
static UDP_REJECTED: AtomicU64 = AtomicU64::new(0);

pub fn set_active(rooms: usize, players: usize) {
    ACTIVE_ROOMS.store(rooms as u64, Ordering::Relaxed);
    CONNECTED_PLAYERS.store(players as u64, Ordering::Relaxed);
}
pub fn record_tick(duration: Duration, overrun: bool) {
    let nanos = duration.as_nanos().min(u64::MAX as u128) as u64;
    TICKS_TOTAL.fetch_add(1, Ordering::Relaxed);
    TICK_LAST_NS.store(nanos, Ordering::Relaxed);
    TICK_MAX_NS.fetch_max(nanos, Ordering::Relaxed);
    if overrun { TICK_OVERRUNS.fetch_add(1, Ordering::Relaxed); }
}
pub fn udp_accepted() { UDP_ACCEPTED.fetch_add(1, Ordering::Relaxed); }
pub fn udp_rejected() { UDP_REJECTED.fetch_add(1, Ordering::Relaxed); }

fn render() -> String {
    let seconds = |nanos: u64| format!("{:.9}", nanos as f64 / 1_000_000_000.0);
    format!(
        "# HELP duche_game_server_up Game server process is serving metrics.\n# TYPE duche_game_server_up gauge\nduche_game_server_up 1\n\
         # HELP duche_simulation_ticks_total Total authoritative simulation ticks.\n# TYPE duche_simulation_ticks_total counter\nduche_simulation_ticks_total {}\n\
         # HELP duche_simulation_tick_duration_seconds Last authoritative tick duration.\n# TYPE duche_simulation_tick_duration_seconds gauge\nduche_simulation_tick_duration_seconds {}\n\
         # HELP duche_simulation_tick_duration_max_seconds Maximum observed tick duration since process start.\n# TYPE duche_simulation_tick_duration_max_seconds gauge\nduche_simulation_tick_duration_max_seconds {}\n\
         # HELP duche_simulation_tick_overruns_total Ticks that completed after their target deadline.\n# TYPE duche_simulation_tick_overruns_total counter\nduche_simulation_tick_overruns_total {}\n\
         # HELP duche_active_rooms Active rooms in this game-server process.\n# TYPE duche_active_rooms gauge\nduche_active_rooms {}\n\
         # HELP duche_connected_players Connected human players across active rooms.\n# TYPE duche_connected_players gauge\nduche_connected_players {}\n\
         # HELP duche_udp_inputs_accepted_total Authenticated and sequence-valid UDP inputs.\n# TYPE duche_udp_inputs_accepted_total counter\nduche_udp_inputs_accepted_total {}\n\
         # HELP duche_udp_inputs_rejected_total Invalid, unauthenticated or replayed UDP inputs.\n# TYPE duche_udp_inputs_rejected_total counter\nduche_udp_inputs_rejected_total {}\n",
        TICKS_TOTAL.load(Ordering::Relaxed),
        seconds(TICK_LAST_NS.load(Ordering::Relaxed)),
        seconds(TICK_MAX_NS.load(Ordering::Relaxed)),
        TICK_OVERRUNS.load(Ordering::Relaxed),
        ACTIVE_ROOMS.load(Ordering::Relaxed),
        CONNECTED_PLAYERS.load(Ordering::Relaxed),
        UDP_ACCEPTED.load(Ordering::Relaxed),
        UDP_REJECTED.load(Ordering::Relaxed)
    )
}

fn serve(mut socket: TcpStream) -> io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(2)))?;
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(socket.try_clone()?);
    let mut first = String::new();
    if reader.read_line(&mut first)? == 0 { return Ok(()); }
    let path = first.split_whitespace().nth(1).unwrap_or("/");
    let (status, content_type, body) = match path {
        "/metrics" => ("200 OK", "text/plain; version=0.0.4; charset=utf-8", render()),
        "/healthz" => ("200 OK", "text/plain; charset=utf-8", "ok\n".to_owned()),
        _ => ("404 Not Found", "text/plain; charset=utf-8", "not found\n".to_owned()),
    };
    write!(socket, "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    socket.write_all(body.as_bytes())?;
    socket.flush()
}

pub fn start() -> io::Result<String> {
    if std::env::var("DUCHE_METRICS_ENABLED").as_deref() == Ok("0") { return Ok("DISABLED".into()); }
    let agones = std::env::var("DUCHE_AGONES_ENABLED").as_deref() == Ok("1");
    if !agones && std::env::var("DUCHE_METRICS_ENABLED").as_deref() != Ok("1") { return Ok("DISABLED".into()); }
    let bind = std::env::var("DUCHE_METRICS_BIND").unwrap_or_else(|_| if agones { "0.0.0.0:9464".into() } else { "127.0.0.1:9464".into() });
    let listener = TcpListener::bind(&bind)?;
    let address = listener.local_addr()?.to_string();
    std::thread::Builder::new().name("duche-prometheus-exporter".into()).spawn(move || {
        for incoming in listener.incoming() {
            if let Ok(socket) = incoming {
                std::thread::spawn(move || { let _ = serve(socket); });
            }
        }
    }).map_err(io::Error::other)?;
    Ok(address)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prometheus_export_contains_authoritative_and_udp_metrics() {
        record_tick(Duration::from_millis(8), false);
        udp_accepted();
        udp_rejected();
        let output = render();
        assert!(output.contains("duche_simulation_ticks_total"));
        assert!(output.contains("duche_udp_inputs_accepted_total"));
        assert!(output.contains("duche_udp_inputs_rejected_total"));
    }
}
