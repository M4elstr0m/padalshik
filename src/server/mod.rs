mod api;
mod assets;
mod browser;
mod guard;
mod jobs;
mod reply;
mod routes;
mod scan;

use anyhow::anyhow;
use guard::Guard;
use jobs::Jobs;
use std::{io::Write, path::PathBuf, sync::Arc, thread};
use tiny_http::Server;

const WORKERS: usize = 4;

struct App {
    guard: Guard,
    jobs: Arc<Jobs>,
}

pub fn run(
    out: &mut impl Write,
    port: u16,
    cache: Option<PathBuf>,
    open: bool,
) -> anyhow::Result<()> {
    let server = Server::http(("127.0.0.1", port))
        .map_err(|error| anyhow!("cannot listen on 127.0.0.1:{port}: {error}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .map_or(port, |address| address.port());
    let app = Arc::new(App {
        guard: Guard::new(port)?,
        jobs: Jobs::new(cache),
    });
    let url = format!("http://127.0.0.1:{port}/#{}", app.guard.token());
    writeln!(out, "padalshik web UI: {url}")?;
    if open && browser::open(&url) {
        writeln!(out, "Opened in your browser. Ctrl+C stops the server.")?;
    } else {
        writeln!(out, "Open that link in a browser. Ctrl+C stops the server.")?;
    }
    out.flush()?;
    let server = Arc::new(server);
    let workers: Vec<_> = (0..WORKERS)
        .map(|_| {
            let (server, app) = (Arc::clone(&server), Arc::clone(&app));
            thread::spawn(move || serve(&server, &app))
        })
        .collect();
    for worker in workers {
        let _ = worker.join();
    }
    Ok(())
}

fn serve(server: &Server, app: &App) {
    for mut request in server.incoming_requests() {
        let reply = routes::route(&mut request, app);
        let _ = request.respond(reply);
    }
}
