# mock_sse

A simple Rust project demonstrating Server-Sent Events (SSE) using Hyper and Tokio.

## Prerequisites
- Rust (https://www.rust-lang.org/tools/install)
- Cargo (comes with Rust)

## Setup
1. Clone the repository or download the source code.
2. Navigate to the project directory:
   ```sh
   cd mock_sse
   ```
3. Build the project:
   ```sh
   cargo build --release
   ```

## Running the Server
Start the server with:
```sh
cargo run
```

By default, the server listens on `127.0.0.1:3000` (localhost). To allow external connections (not just loopback), change the address in `src/main.rs`:
```rust
let addr = ([0, 0, 0, 0], 3000).into();
```
This will make the server listen on all network interfaces.

## Accessing the SSE Demo
- Open your browser and visit: [http://localhost:3000](http://localhost:3000)
- The SSE event stream endpoint is: [http://localhost:3000/events](http://localhost:3000/events)

## Notes
- The server sends a JSON-formatted message every 2 seconds via SSE.
- For development, you may need to allow firewall access if listening on `0.0.0.0`.

## License
MIT
