//! Agones lifecycle integration. The local server remains runnable without Kubernetes.
use std::{
    io,
    sync::{atomic::AtomicBool, atomic::Ordering, mpsc, Arc},
    thread,
    time::{Duration, Instant},
};

pub fn start(enabled: bool, match_finished: Arc<AtomicBool>) -> io::Result<()> {
    if !enabled {
        return Ok(());
    }
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);
    thread::Builder::new()
        .name("duche-agones-sdk".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = ready_tx.send(Err(format!("Tokio runtime: {error}")));
                    return;
                }
            };
            runtime.block_on(async move {
                let mut sdk = match agones::Sdk::new(None, None).await {
                    Ok(sdk) => sdk,
                    Err(error) => {
                        let _ = ready_tx.send(Err(format!("Agones SDK connect: {error:?}")));
                        return;
                    }
                };
                if let Err(error) = sdk.ready().await {
                    let _ = ready_tx.send(Err(format!("Agones Ready: {error:?}")));
                    return;
                }
                let health = sdk.health_check();
                let _ = ready_tx.send(Ok(()));
                let mut finished_at: Option<Instant> = None;
                loop {
                    if health.send(()).await.is_err() {
                        eprintln!("Agones health channel closed");
                        break;
                    }
                    if match_finished.load(Ordering::Acquire) {
                        let finished = finished_at.get_or_insert_with(Instant::now);
                        if finished.elapsed() >= Duration::from_secs(15) {
                            if let Err(error) = sdk.shutdown().await {
                                eprintln!("Agones shutdown failed: {error:?}");
                            }
                            break;
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
            });
        })
        .map_err(io::Error::other)?;
    match ready_rx.recv_timeout(Duration::from_secs(40)) {
        Ok(Ok(())) => {
            println!("AGONES_READY");
            Ok(())
        }
        Ok(Err(error)) => Err(io::Error::other(error)),
        Err(error) => Err(io::Error::other(format!("Agones SDK readiness timeout: {error}"))),
    }
}
