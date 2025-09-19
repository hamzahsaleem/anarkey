use std::env;
use std::process::exit;
use key_recovery::k256 as curve_secp256k1;
use key_recovery::p256 as curve_p256;
use key_recovery::p384 as curve_p384;
use key_recovery::p521 as curve_p521;

/// To run the wallet/key owner, use the following command:
/// Wallet Owner: RUST_LOG=info ./target/release/key-recovery wallet_owner curve_type num_threads n t guardian_1_addr guardian_2_addr ... guardian_n_addr

/// Here is an example to run a setup with curve_type = k256, threads = 1, n=4 guardians, t=f+1=2 threshold
/// All guardians must be running before starting the wallet_owner
/// Guardian 1: RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8081
/// Guardian 2: RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8082
/// Guardian 3: RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8083
/// Guardian 4: RUST_LOG=info ./target/release/key-recovery guardian k256 127.0.0.1:8084
/// Wallet Owner: RUST_LOG=info ./target/release/key-recovery wallet_owner k256 1 4 2 127.0.0.1:8081 127.0.0.1:8082 127.0.0.1:8083 127.0.0.1:8084

#[tokio::main]
async fn main() {

    let args: Vec<String> = env::args().collect();

    let curve_type = &args[2];

    if curve_type == "p256"{
        curve_p256::run_loop::run_loop().await;
    }
    else if curve_type == "p384"{
        let _ = curve_p384::run_loop::run_loop().await;
    }
    else if curve_type == "p521"{
        let _ = curve_p521::run_loop::run_loop().await;
    }
    else if curve_type == "k256" {
        let _ = curve_secp256k1::run_loop::run_loop().await;
    }
    else {
        println!("Invalid curve type. Use 'k256', 'p256', 'p384', or 'p521'.");
        exit(1);
    }

}