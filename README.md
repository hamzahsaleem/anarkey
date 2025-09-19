# ANARKey — A New Approach to (Socially) Recover Keys

ANARKey is a **social key recovery** scheme implemented in Rust. A **wallet owner** (the key owner) protects their key by distributing recovery data across a set of **guardians**. If the wallet owner loses access, any quorum of guardians (threshold _t_ out of _n_) can help recover the key.

This repository contains a single binary that can be run in two roles:

- `guardian` — runs a guardian service bound to a given `(ip:port)`
- `wallet_owner` — runs the wallet/key owner client that coordinates with guardians

---

## ✨ Features

- Threshold-based social recovery (`t-of-n`)
- Multiple NIST/SECG curves supported: **k256**, **p256**, **p384**, **p521**
- Tokio-based async runtime
- Simple CLI interface and environment-driven logging (`RUST_LOG`)

---

## 🧰 Prerequisites

- Rust toolchain (1.75+ recommended)  
  Install via [rustup](https://rustup.rs), then:
  ```bash
  rustup update
  cargo --version
  ```

- (Optional) Open ports on localhost or across machines for guardians to bind to (e.g., `127.0.0.1:8081`)

---

## ⚙️ Build

```bash
cargo build --release
```

This produces the binary at:

```
./target/release/key-recovery
```

---

## 🚀 Run

ANARKey is started by launching **guardians first**, then the **wallet owner**.

### 1) Start Guardians

Each guardian runs as its own process (can be on the same machine using different ports, or on separate machines).  
**Syntax**:
```bash
RUST_LOG=info ./target/release/key-recovery guardian <curve_type> <bind_addr>
```

**Examples (all on localhost):**
```bash
RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8081
RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8082
RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8083
RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8084
```

> Tip: Run these in separate terminals or with a process supervisor (tmux, systemd, docker, etc.).

---

### 2) Start Wallet Owner

After **all guardians are up**, launch the wallet owner with the desired curve, thread count, committee size, threshold, and the list of guardian addresses.

**Syntax**:
```bash
RUST_LOG=info ./target/release/key-recovery wallet_owner <curve_type> <num_threads> <n> <t> <guardian_1_addr> ... <guardian_n_addr>
```

**Example (k256, 1 thread, n=4, t=2):**
```bash
RUST_LOG=info ./target/release/key-recovery wallet_owner k256 1 4 2 \
  127.0.0.1:8081 \
  127.0.0.1:8082 \
  127.0.0.1:8083 \
  127.0.0.1:8084
```

---

## 🔢 CLI Arguments

| Role          | Arg                          | Description                                                                 |
|---------------|-------------------------------|-----------------------------------------------------------------------------|
| `guardian`    | `<curve_type>`                | One of: `k256`, `p256`, `p384`, `p521`                                      |
|               | `<bind_addr>`                 | The `ip:port` to listen on (e.g., `127.0.0.1:8081`)                         |
| `wallet_owner`| `<curve_type>`                | One of: `k256`, `p256`, `p384`, `p521`                                      |
|               | `<num_threads>`               | Worker threads for the wallet owner client (e.g., `1`)                      |
|               | `<n>`                         | Total number of guardians                                                   |
|               | `<t>`                         | Threshold (minimum guardians required), typically `f+1`                     |
|               | `<guardian_i_addr>`           | The `ip:port` of each guardian, repeated exactly `n` times                  |

**Supported Curves**
- `k256` — secp256k1 (K-256)
- `p256` — NIST P-256
- `p384` — NIST P-384
- `p521` — NIST P-521

---

## 🪵 Logging

Use `RUST_LOG` to control verbosity (powered by `env_logger`/`tracing` depending on your setup).

Examples:
```bash
RUST_LOG=info   ./target/release/key-recovery ...
RUST_LOG=debug  ./target/release/key-recovery ...
RUST_LOG=trace  ./target/release/key-recovery ...
```

---

## 🧪 Local Dev Tips

- **Multiple guardians on one machine:** use different ports as shown above.
- **Cross-machine runs:** pass routable IPs instead of `127.0.0.1` and ensure firewalls allow inbound TCP on those ports.
- **Threading:** start with `num_threads=1`; increase only if your run loop supports it.
- **Curves:** choose the same curve for all processes in a single experiment.

---

## 🔐 Security Notes

- Run guardians on trusted infrastructure; leaks or compromise of guardian state can affect recovery security.
- Always use the same curve across the wallet owner and guardians for a given session.
- Consider transport security (TLS) and authentication in production deployments.

---

## 🧰 Troubleshooting

- **`Invalid curve type`** — ensure you typed one of `k256`, `p256`, `p384`, `p521`.
- **Wallet owner hangs on connect** — verify all guardian processes are running and reachable at the given addresses.
- **Port already in use** — pick a different `ip:port` or stop the conflicting process.
- **Mismatched `n` or address list** — `<n>` must equal the number of guardian addresses you pass.

---

## 📄 License

Apache-2.0

---

## 🙌 Acknowledgments

If you use ANARKey in academic work, please cite the repository and the social recovery component as **ANARKey**.
