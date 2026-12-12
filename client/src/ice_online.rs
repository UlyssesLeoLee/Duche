//! Bevy-safe online adapter. Network I/O runs on worker threads; UDP carries sequenced input and TCP carries snapshots/control.
use std::{
    io::{self, BufReader},
    net::{TcpStream, ToSocketAddrs, UdpSocket},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    time::{Duration, Instant},
};
use bevy::prelude::Resource;
use nemesis_core::{
    ice::{Input, Role, World, Result as Outcome},
    ice_net::{Request, Reply, UdpInput, VERSION, MAX_REPLY, MAX_UDP_REQUEST, read_frame, write_frame},
};

#[derive(Default)]
struct Exchange {
    input: Input,
    snapshot: Option<World>,
    status: String,
    room: Option<u64>,
    humans: usize,
    started: bool,
    rematch: bool,
    rating: i32,
    ranked: bool,
}
#[derive(Resource)]
pub struct Network { shared: Arc<Mutex<Exchange>> }

impl Network {
    pub fn launch(addr: String, udp_addr: Option<String>, role: Role, ranked: bool) -> Self {
        let shared = Arc::new(Mutex::new(Exchange::default()));
        let copy = shared.clone();
        std::thread::spawn(move || worker(addr, udp_addr, role, ranked, copy));
        Self { shared }
    }
    pub fn exchange(&self, input: Input) -> Option<World> {
        let mut x = self.shared.lock().unwrap();
        let p = &mut x.input;
        p.drive = input.drive;
        p.aim = input.aim;
        if input.swap.is_some() { p.swap = input.swap; }
        if input.forge.is_some() { p.forge = input.forge; }
        if input.fuse.is_some() { p.fuse = input.fuse; }
        p.boost |= input.boost;
        p.ram |= input.ram;
        p.shield |= input.shield;
        p.tow |= input.tow;
        p.tow_enemy |= input.tow_enemy;
        p.repair |= input.repair;
        p.nitro |= input.nitro;
        p.ping |= input.ping;
        for i in 0..4 { p.extra[i] |= input.extra[i]; }
        if input.tow || input.tow_enemy || input.extra[2] { p.target = input.target; }
        if input.choice.is_some() { p.choice = input.choice; }
        x.snapshot.take()
    }
    pub fn rematch(&self) {
        let mut x = self.shared.lock().unwrap();
        x.rematch = true;
        x.snapshot = None;
        x.status = "REMATCHING".into();
    }
    pub fn status(&self) -> String {
        let x = self.shared.lock().unwrap();
        format!("{} {} | {} /10 | MMR {}", if x.ranked { "RANK" } else { "CASUAL" }, x.status, x.humans, x.rating)
    }
}

fn seat_order(slot: usize) -> Vec<usize> {
    let team = slot / 5;
    let mut order = vec![slot];
    order.extend((team * 5..team * 5 + 5).filter(|&i| i != slot));
    order.extend((1 - team) * 5..(1 - team) * 5 + 5);
    order
}
fn local_view(mut world: World, slot: usize) -> World {
    let team = slot / 5;
    let order = seat_order(slot);
    let mut inverse = [0; 10];
    for (i, &j) in order.iter().enumerate() { inverse[j] = i; }
    world.cars = order.into_iter().map(|i| {
        let mut car = world.cars[i].clone();
        car.team = if car.team == team { 0 } else { 1 };
        car.ally_touch = car.ally_touch.map(|(j, tick)| (inverse[j], tick));
        car.enemy_touch = car.enemy_touch.map(|(j, tick)| (inverse[j], tick));
        car.deck.last_target = car.deck.last_target.map(|j| inverse[j]);
        car.deck.mark = car.deck.mark.map(|(k, j, tick)| (k, inverse[j], tick));
        car
    }).collect();
    if team == 1 {
        world.result = match world.result {
            Some(Outcome::Blue) => Some(Outcome::Red),
            Some(Outcome::Red) => Some(Outcome::Blue),
            other => other,
        };
    }
    world
}

fn udp_session(
    writer: &mut TcpStream,
    reader: &mut BufReader<TcpStream>,
    udp_addr: &str,
    room: u64,
    slot: usize,
    token: String,
    shared: Arc<Mutex<Exchange>>,
) -> io::Result<bool> {
    let remote = udp_addr.to_socket_addrs()?.next().ok_or_else(|| io::Error::other("invalid UDP endpoint"))?;
    let bind_addr = if remote.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
    let socket = UdpSocket::bind(bind_addr)?;
    socket.connect(remote)?;
    socket.set_write_timeout(Some(Duration::from_secs(1)))?;

    let stop = Arc::new(AtomicBool::new(false));
    let sender_stop = stop.clone();
    let sender_shared = shared.clone();
    let sender_socket = socket.try_clone()?;
    let sender = std::thread::Builder::new().name("duche-udp-client-input".into()).spawn(move || {
        let mut sequence = 0u64;
        let interval = Duration::from_millis(16);
        let mut deadline = Instant::now();
        while !sender_stop.load(Ordering::Acquire) {
            deadline += interval;
            let mut input = {
                let mut state = sender_shared.lock().unwrap();
                let current = state.input;
                state.input = Input { drive: current.drive, aim: current.aim, ..Default::default() };
                current
            };
            input.target = input.target.and_then(|index| seat_order(slot).get(index).copied());
            sequence = sequence.wrapping_add(1).max(1);
            let packet = UdpInput { version: VERSION, room, slot, token: token.clone(), seq: sequence, input };
            if let Ok(bytes) = serde_json::to_vec(&packet) {
                if bytes.len() <= MAX_UDP_REQUEST { let _ = sender_socket.send(&bytes); }
            }
            let now = Instant::now();
            if deadline > now { std::thread::sleep(deadline - now); }
            else if now.duration_since(deadline) > interval * 4 { deadline = now; }
        }
    }).map_err(io::Error::other)?;

    let outcome = (|| -> io::Result<bool> {
        loop {
            let rematch = {
                let mut state = shared.lock().unwrap();
                let value = state.rematch;
                state.rematch = false;
                value
            };
            if rematch { return Ok(true); }
            write_frame(writer, &Request::Snapshot)?;
            let frame = read_frame(reader, MAX_REPLY)?.ok_or_else(|| io::Error::other("server disconnected"))?;
            let message: Reply = serde_json::from_slice(&frame).map_err(io::Error::other)?;
            match message {
                Reply::Snapshot { room: snapshot_room, humans, started, world, rating, .. }
                    if snapshot_room == room && world.cars.len() == 10 => {
                    let mut state = shared.lock().unwrap();
                    state.room = Some(room);
                    state.humans = humans;
                    state.started = started;
                    state.rating = rating.points;
                    state.status = if started { "ONLINE · UDP INPUT" } else { "MATCHING · UDP INPUT" }.into();
                    state.snapshot = Some(local_view(world, slot));
                }
                _ => return Err(io::Error::other("invalid UDP-mode snapshot")),
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    })();
    stop.store(true, Ordering::Release);
    let _ = sender.join();
    outcome
}

fn worker(addr: String, udp_addr: Option<String>, role: Role, ranked: bool, shared: Arc<Mutex<Exchange>>) {
    let mut resume: Option<(u64, String)> = None;
    let join_ticket = std::env::args().find_map(|arg| arg.strip_prefix("--join-ticket=").map(str::to_owned));
    let filename = std::env::var_os("DUCHE_ICE_ACCOUNT_FILE").map(std::path::PathBuf::from);
    let mut account = filename.as_ref().and_then(|path| std::fs::read_to_string(path).ok()).map(|value| value.trim().to_owned()).filter(|value| !value.is_empty());

    loop {
        {
            let mut state = shared.lock().unwrap();
            state.status = if resume.is_some() { "RECONNECTING" } else { "CONNECTING" }.into();
            state.input = Input::default();
        }
        let result = (|| -> io::Result<()> {
            let address = addr.to_socket_addrs()?.next().ok_or_else(|| io::Error::other("invalid TCP address"))?;
            let mut writer = TcpStream::connect_timeout(&address, Duration::from_secs(3))?;
            writer.set_read_timeout(Some(Duration::from_secs(5)))?;
            writer.set_write_timeout(Some(Duration::from_secs(5)))?;
            writer.set_nodelay(true)?;
            let mut reader = BufReader::new(writer.try_clone()?);
            write_frame(&mut writer, &Request::Join {
                version: VERSION, role, room: resume.as_ref().map(|value| value.0),
                resume: resume.as_ref().map(|value| value.1.clone()), account: account.clone(),
                ranked, ticket: join_ticket.clone()
            })?;
            let frame = read_frame(&mut reader, MAX_REPLY)?.ok_or_else(|| io::Error::other("no join reply"))?;
            let message: Reply = serde_json::from_slice(&frame).map_err(io::Error::other)?;
            let (room, slot, token) = match message {
                Reply::Joined { room, slot, token, account: issued, rating, ranked } => {
                    if let Some(value) = issued {
                        if let Some(path) = &filename {
                            use std::io::Write;
                            let mut options = std::fs::OpenOptions::new();
                            options.write(true).create_new(true);
                            #[cfg(unix)] {
                                use std::os::unix::fs::OpenOptionsExt;
                                options.mode(0o600);
                            }
                            let mut file = options.open(path)?;
                            file.write_all(value.as_bytes())?;
                            file.sync_all()?;
                        }
                        account = Some(value);
                    }
                    let mut state = shared.lock().unwrap();
                    state.rating = rating.points;
                    state.ranked = ranked;
                    (room, slot, token)
                }
                Reply::Error { message } => {
                    shared.lock().unwrap().status = message.clone();
                    return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
                }
                _ => return Err(io::Error::other("invalid join reply")),
            };
            if slot >= 10 { return Err(io::Error::other("invalid slot")); }
            resume = Some((room, token.clone()));

            if let Some(udp_endpoint) = udp_addr.as_ref() {
                if udp_session(&mut writer, &mut reader, udp_endpoint, room, slot, token, shared.clone())? {
                    resume = None;
                }
                return Ok(());
            }

            let mut sequence = 0u64;
            loop {
                let (mut input, rematch) = {
                    let mut state = shared.lock().unwrap();
                    let current = state.input;
                    state.input = Input { drive: current.drive, ..Default::default() };
                    let rematch = state.rematch;
                    state.rematch = false;
                    (current, rematch)
                };
                if rematch { resume = None; return Ok(()); }
                input.target = input.target.and_then(|index| seat_order(slot).get(index).copied());
                sequence += 1;
                write_frame(&mut writer, &Request::Input { seq: sequence, input })?;
                let frame = read_frame(&mut reader, MAX_REPLY)?.ok_or_else(|| io::Error::other("server disconnected"))?;
                let reply: Reply = serde_json::from_slice(&frame).map_err(io::Error::other)?;
                match reply {
                    Reply::Snapshot { room: snapshot_room, ack, humans, started, world, rating }
                        if snapshot_room == room && ack == sequence && world.cars.len() == 10 => {
                        let mut state = shared.lock().unwrap();
                        state.room = Some(room);
                        state.humans = humans;
                        state.started = started;
                        state.rating = rating.points;
                        state.status = if started { "ONLINE" } else { "MATCHING" }.into();
                        state.snapshot = Some(local_view(world, slot));
                    }
                    _ => return Err(io::Error::other("invalid snapshot")),
                }
                std::thread::sleep(Duration::from_millis(15));
            }
        })();
        if let Err(error) = result {
            shared.lock().unwrap().status = format!("OFFLINE: {error}");
            if error.kind() == io::ErrorKind::PermissionDenied { return; }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
