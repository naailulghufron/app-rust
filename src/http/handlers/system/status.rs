use std::process::Command;
use std::sync::OnceLock;
use std::time::Instant;

use laravel::db::{self, sqlx, sqlx::Postgres};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

static STARTED: OnceLock<Instant> = OnceLock::new();

/// Remembers when the process started, so the status page can show the app's uptime.
pub fn mark_started() {
    STARTED.get_or_init(Instant::now);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    version: &'static str,
    environment: String,
    app_uptime_seconds: u64,
    host_uptime_seconds: Option<u64>,
    cpu_cores: usize,
    load_average: Option<[f64; 3]>,
    memory: Option<Usage>,
    swap: Option<Usage>,
    app_memory_bytes: Option<u64>,
    disks: Vec<Disk>,
    database: Database,
    queue: Queue,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    total_bytes: u64,
    used_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Disk {
    label: &'static str,
    mount: String,
    total_bytes: u64,
    used_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Database {
    ok: bool,
    latency_ms: Option<f64>,
    size_bytes: Option<i64>,
    connections: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Queue {
    pending: Option<i64>,
    failed: Option<i64>,
}

pub async fn show() -> laravel::Result<Page> {
    let status = Status {
        version: env!("CARGO_PKG_VERSION"),
        environment: format!("{:?}", laravel::config().app.env).to_lowercase(),
        app_uptime_seconds: STARTED.get().map_or(0, |at| at.elapsed().as_secs()),
        host_uptime_seconds: proc("/proc/uptime")
            .and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok())
            .map(|seconds| seconds as u64),
        cpu_cores: std::thread::available_parallelism().map_or(1, |cores| cores.get()),
        load_average: load_average(),
        memory: meminfo("MemTotal", "MemAvailable"),
        swap: meminfo("SwapTotal", "SwapFree").filter(|swap| swap.total_bytes > 0),
        app_memory_bytes: proc("/proc/self/status").and_then(|text| kib_field(&text, "VmRSS")),
        disks: [("Application", "."), ("Storage", "storage")]
            .into_iter()
            .filter_map(|(label, path)| disk(label, path))
            .collect(),
        database: database().await,
        queue: queue().await,
    };

    Ok(inertia::render("System/Status", props! { status => status }))
}

fn proc(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn load_average() -> Option<[f64; 3]> {
    let text = proc("/proc/loadavg")?;
    let mut fields = text.split_whitespace().map(|field| field.parse().ok());
    Some([fields.next()??, fields.next()??, fields.next()??])
}

fn kib_field(text: &str, name: &str) -> Option<u64> {
    let line = text.lines().find(|line| line.starts_with(&format!("{name}:")))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

fn meminfo(total: &str, free: &str) -> Option<Usage> {
    let text = proc("/proc/meminfo")?;
    let total_bytes = kib_field(&text, total)?;
    let free_bytes = kib_field(&text, free)?;
    Some(Usage {
        total_bytes,
        used_bytes: total_bytes.saturating_sub(free_bytes),
    })
}

/// `df -kP` is POSIX, so this works without a native `statvfs` binding.
fn disk(label: &'static str, path: &str) -> Option<Disk> {
    let output = Command::new("df").args(["-kP", path]).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let fields: Vec<&str> = text.lines().nth(1)?.split_whitespace().collect();
    let total: u64 = fields.get(1)?.parse().ok()?;
    let used: u64 = fields.get(2)?.parse().ok()?;
    Some(Disk {
        label,
        mount: fields.get(5)?.to_string(),
        total_bytes: total * 1024,
        used_bytes: used * 1024,
    })
}

async fn database() -> Database {
    let mut database = Database {
        ok: false,
        latency_ms: None,
        size_bytes: None,
        connections: None,
    };
    let Ok(connection) = db::default_connection_for::<Postgres>() else {
        return database;
    };
    let Ok(mut native) = connection.acquire().await else {
        return database;
    };

    let started = Instant::now();
    database.ok = sqlx::query("SELECT 1").execute(&mut *native).await.is_ok();
    database.latency_ms = database.ok.then(|| started.elapsed().as_secs_f64() * 1000.0);
    database.size_bytes = sqlx::query_scalar("SELECT pg_database_size(current_database())")
        .fetch_one(&mut *native)
        .await
        .ok();
    database.connections =
        sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()")
            .fetch_one(&mut *native)
            .await
            .ok();
    database
}

async fn queue() -> Queue {
    let Ok(connection) = db::default_connection_for::<Postgres>() else {
        return Queue {
            pending: None,
            failed: None,
        };
    };
    let Ok(mut native) = connection.acquire().await else {
        return Queue {
            pending: None,
            failed: None,
        };
    };

    Queue {
        pending: sqlx::query_scalar("SELECT count(*) FROM jobs")
            .fetch_one(&mut *native)
            .await
            .ok(),
        failed: sqlx::query_scalar("SELECT count(*) FROM failed_jobs")
            .fetch_one(&mut *native)
            .await
            .ok(),
    }
}
