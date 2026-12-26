# My Adblock

A Rust DNS filtering prototype.

## Features

- Domain block rules
- Domain allow exceptions
- Hosts-file rule parsing
- DNS forwarding to Cloudflare
- DNS responses for blocked A records
- Basic request statistics

## Run

cargo run

## Test

cargo test

## DNS address

127.0.0.1 port 5353

## Important limitations

This is a development prototype. It is not a complete
EasyList-compatible engine or a system-wide DNS service.

It currently handles UDP DNS and blocks A records.
It does not yet implement TCP DNS, DNS-over-HTTPS,
DNS-over-TLS, caching, or advanced filter syntax.
