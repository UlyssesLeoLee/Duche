//! Server-authoritative external Agent runtime for Ice Breakout.
//! Remote agents choose bounded strategic intents; Rust retains legal controls and 60 Hz physics.
use std::{
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Duration,
};

use nemesis_core::ice::{self, World};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Directive {
    pub plan: u8,
    pub aggression: f32,
    pub target: Option<usize>,
}

#[derive(Clone, Debug)]
struct AgentRequest {
    observation: Value,
    bot_slots: [bool; 10],
    team: usize,
}

#[derive(Debug)]
struct AgentReply {
    directives: Option<[Option<Directive>; 10]>,
    status: String,
}

pub struct AgentBrain {
    requests: Option<SyncSender<AgentRequest>>,
    replies: Receiver<AgentReply>,
    directives: [Option<Directive>; 10],
    expires_at: [u32; 10],
    status: String,
    model: String,
    interval_ticks: u32,
    last_request_tick: u32,
    pending: bool,
}

impl AgentBrain {
    pub fn new() -> Self {
        let legacy_key = env("MINIMAX_API_KEY");
        let key = env("DUCHE_AI_API_KEY").or_else(|| legacy_key.clone());
        let base = env("DUCHE_AI_BASE_URL")
            .or_else(|| env("MINIMAX_BASE_URL"))
            .or_else(|| legacy_key.as_ref().map(|_| "https://api.minimax.io/v1".to_owned()));
        let model = env("DUCHE_AI_MODEL")
            .or_else(|| env("MINIMAX_MODEL"))
            .unwrap_or_else(|| if legacy_key.is_some() { "MiniMax-M3".into() } else { "custom-agent".into() });
        let interval_secs = env("DUCHE_AI_INTERVAL_SECS")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(5)
            .clamp(3, 30);
        let (reply_tx, replies) = mpsc::channel();
        let (request_tx, request_rx) = mpsc::sync_channel::<AgentRequest>(1);
        let mut status = "NATIVE AI / EXTERNAL AGENT NOT CONFIGURED".to_owned();

        let requests = if let Some(base) = base {
            let key_for_thread = key.clone();
            let model_for_thread = model.clone();
            let spawned = thread::Builder::new()
                .name("duche-server-agent".into())
                .spawn(move || {
                    let client = reqwest::blocking::Client::builder()
                        .timeout(Duration::from_secs(8))
                        .build();
                    let Ok(client) = client else {
                        let _ = reply_tx.send(AgentReply {
                            directives: None,
                            status: "EXTERNAL AGENT CLIENT INIT FAILED / NATIVE AI".into(),
                        });
                        return;
                    };
                    while let Ok(request) = request_rx.recv() {
                        let result = request_agent(
                            &client,
                            &base,
                            key_for_thread.as_deref(),
                            &model_for_thread,
                            request,
                        );
                        let reply = match result {
                            Ok(directives) => AgentReply {
                                directives: Some(directives),
                                status: format!("{} / SERVER AGENT ONLINE", model_for_thread),
                            },
                            Err(error) => AgentReply {
                                directives: None,
                                status: format!("EXTERNAL AGENT {} / NATIVE AI", error),
                            },
                        };
                        if reply_tx.send(reply).is_err() {
                            break;
                        }
                    }
                });
            if spawned.is_ok() {
                status = format!("{model} / SERVER AGENT CONNECTING");
                Some(request_tx)
            } else {
                status = "EXTERNAL AGENT WORKER START FAILED / NATIVE AI".into();
                None
            }
        } else {
            if key.is_some() {
                status = "DUCHE_AI_BASE_URL REQUIRED / NATIVE AI".into();
            }
            None
        };

        Self {
            requests,
            replies,
            directives: [None; 10],
            expires_at: [0; 10],
            status,
            model,
            interval_ticks: interval_secs * 60,
            last_request_tick: 0,
            pending: false,
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn directive_for(&self, slot: usize, tick: u32) -> Option<Directive> {
        if slot >= 10 || tick >= self.expires_at[slot] {
            return None;
        }
        self.directives[slot]
    }

    pub fn update(&mut self, world: &World, bot_slots: &[bool; 10], team: usize) {
        while let Ok(reply) = self.replies.try_recv() {
            self.pending = false;
            // Cool down from completion, not request start. Even a timeout gets an observable fallback interval.
            self.last_request_tick = world.tick.max(1);
            self.status = reply.status;
            if let Some(directives) = reply.directives {
                for slot in 0..10 {
                    if bot_slots[slot] {
                        if let Some(directive) = directives[slot] {
                            self.directives[slot] = Some(directive);
                            self.expires_at[slot] = world.tick.saturating_add(self.interval_ticks * 3);
                        }
                    }
                }
            } else {
                // A failed provider must immediately relinquish its stale strategic orders.
                self.directives.fill(None);
                self.expires_at.fill(0);
            }
        }

        for slot in 0..10 {
            if !bot_slots[slot] || world.tick >= self.expires_at[slot] {
                self.directives[slot] = None;
                self.expires_at[slot] = 0;
            }
        }

        let Some(sender) = &self.requests else { return; };
        if self.pending || !bot_slots.iter().any(|is_bot| *is_bot) {
            return;
        }
        if self.last_request_tick != 0
            && world.tick.saturating_sub(self.last_request_tick) < self.interval_ticks
        {
            return;
        }

        let request = AgentRequest {
            observation: observation(world, bot_slots),
            bot_slots: *bot_slots,
            team,
        };
        if sender.try_send(request).is_ok() {
            self.pending = true;
            self.last_request_tick = world.tick.max(1);
            self.status = format!("{} / SERVER AGENT THINKING", self.model);
        }
    }
}

impl Default for AgentBrain {
    fn default() -> Self {
        Self::new()
    }
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn car(racer: &nemesis_core::ice::Racer, slot: usize) -> Value {
    json!({
        "slot": slot,
        "team": racer.team,
        "role": racer.role.name(),
        "tactical_identity": racer.role.identity(),
        "position": {"x": racer.p.x, "z": racer.p.z, "radius": racer.p.len()},
        "velocity": {
            "x": racer.v.x,
            "z": racer.v.z,
            "surface_speed": ice::surface_speed(racer.p, racer.v),
            "radial": racer.v.dot(racer.p.unit())
        },
        "heading": {"x": racer.heading.x, "z": racer.heading.z},
        "hp": racer.hp,
        "energy": racer.energy,
        "shield_ticks": racer.shield,
        "stun_ticks": racer.stun,
        "jam_ticks": racer.jam_ticks,
        "outside": racer.outside,
        "cooldowns": racer.cd,
        "weapon": racer.weapon.name(),
        "armor": racer.armor.name(),
        "upgrade_count": racer.upgrades,
        "upgrade_ranks": racer.ranks,
        "experience": racer.xp,
        "supplies": racer.supplies,
        "item_cooldown": racer.item_cd,
        "grip_ticks": racer.grip_ticks,
        "smoke_ticks": racer.smoke_ticks,
        "drafting": racer.drafting,
        "draft_ticks": racer.draft_ticks,
        "drift_charge": racer.drift_charge,
        "perfect_drifts": racer.perfect_drifts,
        "preferred_range": racer.deck.preferred_range(),
        "active_synergies": racer.deck.active_synergies(),
        "combo_mark": racer.deck.mark.map(|(slot, target, until)| json!({"slot": slot, "target": target, "expires_tick": until})),
        "equipment": racer.deck.slots.iter().enumerate().map(|(i, slot)| { let spec = racer.deck.spec(i); json!({
            "slot": i, "card": slot.card.name(), "rank": slot.rank, "cooldown": slot.cd,
            "min_range": spec.map(|x| x.min_range), "max_range": spec.map(|x| x.max_range),
            "optimal_range": spec.map(|x| x.optimal_range), "damage": spec.map(|x| x.damage),
            "flight": spec.map(|x| format!("{:?}", x.flight))
        })}).collect::<Vec<_>>()
    })
}

pub fn observation(world: &World, bot_slots: &[bool; 10]) -> Value {
    let counts = world.counts();
    let orbs = world.orbs.iter()
        .filter(|orb| orb.ready <= world.tick)
        .map(|orb| json!({
            "x": orb.p.x,
            "z": orb.p.z,
            "radius": orb.p.len()
        }))
        .collect::<Vec<_>>();
    json!({
        "mode": "ice_breakout_5v5",
        "tick": world.tick,
        "remaining_ticks": ice::MATCH_LIMIT.saturating_sub(world.tick),
        "arena": {
            "bowl_radius": ice::R,
            "bowl_depth": ice::H,
            "safe_radius": ice::SAFE,
            "outer_limit": ice::LIMIT,
            "surface": "smooth_slippery_ice",
            "gravity_and_slope_are_authoritative": true
        },
        "rules": {
            "win": "all five teammates must be outside the safety rim at the same time",
            "knock_in_revokes_escape": true,
            "allied_push_can_help": true,
            "teleport": false,
            "hidden_information": false,
            "physics_rate_hz": 60
        },
        "score": {"blue_outside": counts[0], "red_outside": counts[1]},
        "cars": world.cars.iter().enumerate().map(|(i, racer)| car(racer, i)).collect::<Vec<_>>(),
        "projectiles": world.projectiles.iter().map(|p| json!({
            "team": p.team, "weapon": p.card.name(), "flight": format!("{:?}", p.flight),
            "position": {"x": p.p.x, "z": p.p.z},
            "destination": {"x": p.destination.x, "z": p.destination.z},
            "target": p.target, "age_ticks": p.age, "remaining_ticks": p.ttl.saturating_sub(p.age),
            "windup_ticks": p.warmup, "arming_ticks": p.arming, "splash_radius": p.splash
        })).collect::<Vec<_>>(),
        "available_crystals": orbs,
        "controllable_slots": (0..10).filter(|slot| bot_slots[*slot]).collect::<Vec<_>>(),
        "team_coordination": {
            "avoid_duplicate_crystal_routes": true,
            "reserve_rescue_capacity": true,
            "coordinate_interceptors_only_for_real_breakout_threat": true,
            "preserve_role_identity": true
        }
    })
}

pub fn parse_plan(name: &str) -> Option<u8> {
    match name.trim().to_ascii_lowercase().as_str() {
        "escape" => Some(0),
        "intercept" => Some(1),
        "attack" => Some(2),
        "rescue" => Some(3),
        "gather" => Some(4),
        "adaptive" => Some(5),
        "defend" => Some(6),
        _ => None,
    }
}

fn parse_directives(value: Value, expected: &[bool; 10]) -> Result<[Option<Directive>; 10], String> {
    let agents = value["agents"].as_array().ok_or_else(|| "MISSING AGENTS ARRAY".to_owned())?;
    let expected_count = expected.iter().filter(|value| **value).count();
    if agents.len() != expected_count {
        return Err(format!("EXPECTED {expected_count} BOT DIRECTIVES, RECEIVED {}", agents.len()));
    }

    let mut result = [None; 10];
    for agent in agents {
        let slot = agent["slot"].as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .filter(|slot| *slot < 10)
            .ok_or_else(|| "INVALID AGENT SLOT".to_owned())?;
        if !expected[slot] {
            return Err(format!("SLOT {slot} IS NOT AN AI-CONTROLLED SEAT"));
        }
        if result[slot].is_some() {
            return Err(format!("DUPLICATE AGENT SLOT {slot}"));
        }
        let plan = agent["plan"].as_str().and_then(parse_plan)
            .ok_or_else(|| format!("INVALID PLAN FOR SLOT {slot}"))?;
        let aggression = agent["aggression"].as_f64()
            .filter(|value| value.is_finite() && (0.0..=1.0).contains(value))
            .ok_or_else(|| format!("INVALID AGGRESSION FOR SLOT {slot}"))? as f32;
        let target = match agent.get("target_slot") {
            None | Some(Value::Null) => None,
            Some(value) => Some(
                value.as_u64()
                    .and_then(|value| usize::try_from(value).ok())
                    .filter(|target| *target < 10 && *target != slot)
                    .ok_or_else(|| format!("INVALID TARGET FOR SLOT {slot}"))?
            ),
        };
        result[slot] = Some(Directive { plan, aggression, target });
    }
    if (0..10).any(|slot| expected[slot] != result[slot].is_some()) {
        return Err("INCOMPLETE BOT DIRECTIVES".into());
    }
    Ok(result)
}

fn request_agent(
    client: &reqwest::blocking::Client,
    base: &str,
    key: Option<&str>,
    model: &str,
    request: AgentRequest,
) -> Result<[Option<Directive>; 10], String> {
    let slots = (0..10).filter(|slot| request.bot_slots[*slot]).collect::<Vec<_>>();
    let system = format!("You are the tactical director for team {} in a competitive 5v5 ice-bowl vehicle game. Analyze only the supplied public match state. Return exactly one directive for every integer slot in controllable_slots and no other slot. A slot in controllable_slots is an AI seat belonging to your team; every other slot, including all opposing-team seats and human-controlled seats, MUST NOT be directed. Each directive has slot, plan (escape, intercept, attack, rescue, gather, adaptive, defend), aggression (number 0..1), and optional target_slot (integer 0..9, never self). Assign complementary roles, avoid duplicate crystal routes, preserve at least one capable rescuer when allies need help, protect teammates near the rim, and coordinate interceptors only when the opposing team is close to winning. Account for terrain slope, momentum, health, energy, cooldowns, role, equipment order and upgrade ranks. Read active_synergies and combo_mark as executable build state: preserve producer→payload adjacency for Magnet/Harpoon/EMP follow-ups, Primer amplification, Relay range/cadence, Repair→Rescue extraction and Rescue→Repair sustain. When editing a deck, compare the actual ordered synergy value against the movement and objective role; do not sort cards by individual DPS. Maintain the preferred attack band: approach only when outside maximum range, kite or use lateral drift when inside minimum range, and avoid exposing long-windup Rail or fixed-point Mortar shots to predictable movement. Break guided Rocket and Drone locks with smoke, use EMP against energy-dependent builds, respect visible Mine and Mortar warning zones, and preserve ally-only Repair and Rescue lanes. Projectiles and their remaining travel or warning ticks are public combat state; dodge enemy warnings and do not waste attacks on targets already leaving the impact zone. Preserve a natural same-team draft when already aligned and useful; do not chase teammates across the bowl just to force a formation. Encourage controlled lateral slip on the mid-bowl, then release a perfect drift boost only after aligning the chassis outward; do not waste a charged slingshot into a wall or inward vector. Return strategic intents only. Rust will choose legal controls and execute authoritative physics at 60 Hz. Never request teleportation, hidden information, direct physics edits, illegal actions or rule changes. Do not direct or intentionally sabotage the opposing team. Do not reveal chain-of-thought. Return only one JSON object with an agents array.", request.team);
    let payload = json!({
        "model": model,
        "temperature": 0.15,
        "max_tokens": 1600,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": json!({
                "observation": request.observation,
                "controlling_team": request.team,
                "controllable_slots": slots
            }).to_string()}
        ]
    });
    let root = base.trim_end_matches('/');
    let endpoint = if root.ends_with("/chat/completions") {
        root.to_owned()
    } else {
        format!("{root}/chat/completions")
    };
    let builder = client.post(endpoint).json(&payload);
    let builder = if let Some(key) = key.filter(|key| !key.trim().is_empty()) {
        builder.bearer_auth(key)
    } else {
        builder
    };
    let response = builder.send().map_err(|_| "NETWORK/TIMEOUT".to_owned())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }
    let response: Value = response.json().map_err(|_| "BAD RESPONSE JSON".to_owned())?;
    let content = response["choices"][0]["message"]["content"]
        .as_str().ok_or_else(|| "EMPTY AGENT RESPONSE".to_owned())?;
    let start = content.find('{').ok_or_else(|| "INVALID AGENT JSON".to_owned())?;
    let end = content.rfind('}').ok_or_else(|| "INVALID AGENT JSON".to_owned())?;
    let parsed: Value = serde_json::from_str(&content[start..=end])
        .map_err(|_| "INVALID AGENT JSON".to_owned())?;
    parse_directives(parsed, &request.bot_slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots(values: &[usize]) -> [bool; 10] {
        let mut result = [false; 10];
        for slot in values { result[*slot] = true; }
        result
    }

    #[test]
    fn agent_contract_accepts_exact_bot_roster_and_bounded_values() {
        let expected = slots(&[2, 7]);
        let parsed = parse_directives(json!({"agents": [
            {"slot": 2, "plan": "rescue", "aggression": 0.8, "target_slot": 4},
            {"slot": 7, "plan": "intercept", "aggression": 0.65, "target_slot": 1}
        ]}), &expected).unwrap();
        assert_eq!(parsed[2].unwrap().plan, 3);
        assert_eq!(parsed[7].unwrap().plan, 1);
        assert!(parsed[0].is_none());
    }

    #[test]
    fn agent_contract_rejects_human_slots_missing_and_duplicate_directives() {
        let expected = slots(&[2, 7]);
        assert!(parse_directives(json!({"agents": [
            {"slot": 0, "plan": "attack", "aggression": 0.5},
            {"slot": 2, "plan": "rescue", "aggression": 0.5}
        ]}), &expected).is_err());
        assert!(parse_directives(json!({"agents": [
            {"slot": 2, "plan": "rescue", "aggression": 0.5}
        ]}), &expected).is_err());
        assert!(parse_directives(json!({"agents": [
            {"slot": 2, "plan": "rescue", "aggression": 0.5},
            {"slot": 2, "plan": "attack", "aggression": 0.4}
        ]}), &expected).is_err());
    }

    #[test]
    fn agent_contract_rejects_out_of_range_aggression_and_targets() {
        let expected = slots(&[2]);
        assert!(parse_directives(json!({"agents": [
            {"slot": 2, "plan": "attack", "aggression": 1.1}
        ]}), &expected).is_err());
        assert!(parse_directives(json!({"agents": [
            {"slot": 2, "plan": "attack", "aggression": 0.5, "target_slot": 2}
        ]}), &expected).is_err());
    }

    #[test]
    fn observation_contains_public_gameplay_state_and_only_bot_control_mask() {
        let world = World::new(19, nemesis_core::ice::Role::Ares);
        let mask = slots(&[0, 3, 8]);
        let value = observation(&world, &mask);
        assert_eq!(value["mode"], "ice_breakout_5v5");
        assert_eq!(value["controllable_slots"], json!([0, 3, 8]));
        assert_eq!(value["cars"].as_array().unwrap().len(), 10);
        assert!(value["cars"][0].get("drafting").is_some());
        assert!(value["cars"][0].get("drift_charge").is_some());
        assert!(value["cars"][0].get("perfect_drifts").is_some());
        assert!(value.get("accounts").is_none());
        assert!(value.get("tokens").is_none());
    }

    #[test]
    fn custom_agent_endpoint_accepts_openai_compatible_response_without_api_key() {
        use std::{io::{BufRead, BufReader, Read, Write}, net::TcpListener};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" || line.is_empty() { break; }
                if line.to_ascii_lowercase().starts_with("content-length:") {
                    content_length = line.split_once(':').unwrap().1.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; content_length];
            reader.read_exact(&mut body).unwrap();
            let parsed: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(parsed["model"], "test-agent");
            let user_payload: Value = serde_json::from_str(parsed["messages"][1]["content"].as_str().unwrap()).unwrap();
            assert_eq!(user_payload["controlling_team"], 0);
            assert_eq!(user_payload["controllable_slots"], json!([2, 7]));
            let content = r#"{"agents":[{"slot":2,"plan":"rescue","aggression":0.8},{"slot":7,"plan":"intercept","aggression":0.7}]}"#;
            let payload = serde_json::to_vec(&json!({"choices":[{"message":{"content":content}}]})).unwrap();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", payload.len()).unwrap();
            stream.write_all(&payload).unwrap();
        });

        let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(2)).build().unwrap();
        let mut mask = [false; 10];
        mask[2] = true;
        mask[7] = true;
        let result = request_agent(
            &client,
            &format!("http://{address}/v1"),
            None,
            "test-agent",
            AgentRequest {
                observation: json!({"mode":"test"}),
                bot_slots: mask,
                team: 0,
            },
        ).unwrap();
        assert_eq!(result[2].unwrap().plan, 3);
        assert_eq!(result[7].unwrap().plan, 1);
        server.join().unwrap();
    }
}
