use std::thread;
use tiny_http::{Header, Response, Server};

const HTML: &str = r#"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>My-project | Dashboard</title>
<style>
*{box-sizing:border-box}
body{margin:0;background:#10131c;color:#edf0f7;font-family:Arial,sans-serif;padding:24px}
header{display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap}
h1{font-size:26px}
.status{color:#48dc91}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:16px;margin-top:28px}
.card{background:#1c2230;border:1px solid #30394b;border-radius:14px;padding:22px}
.label{color:#9da9bd;font-size:14px}
.value{font-size:32px;font-weight:bold;margin-top:12px}
footer{color:#8792a6;margin-top:28px;font-size:13px}
</style>
</head>
<body>
<header>
<div><h1>My-project</h1><p>DNS Adblock Dashboard</p></div>
<div class="status">● Dashboard online</div>
</header>
<div class="grid">
<div class="card"><div class="label">Dashboard status</div><div class="value status">ONLINE</div></div>
<div class="card"><div class="label">DNS server</div><div class="value">5353</div></div>
<div class="card"><div class="label">Dashboard port</div><div class="value">8080</div></div>
<div class="card"><div class="label">Refresh</div><div class="value">5 sec</div></div>
</div>
<footer>My-project · Personal DNS protection · Dashboard prototype</footer>
</body>
</html>"#;

pub fn start() {
    thread::spawn(|| {
        let server = match Server::http("0.0.0.0:8080") {
            Ok(server) => server,
            Err(error) => {
                eprintln!("[DASHBOARD ERROR] {error}");
                return;
            }
        };

        println!("[DASHBOARD] http://0.0.0.0:8080");

        for request in server.incoming_requests() {
            let response = Response::from_string(HTML).with_header(
                Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap(),
            );
            let _ = request.respond(response);
        }
    });
}
