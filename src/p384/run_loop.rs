use std::env;
use std::process::exit;
use std::sync::{Arc, Mutex};
use p384::{AffinePoint, CompressedPoint, FieldBytes, Scalar};
use p384::elliptic_curve::group::GroupEncoding;
use p384::elliptic_curve::PrimeField;
use log::{debug, info};
use rayon::ThreadPoolBuilder;
use sha2::Sha384;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;
use crate::p384::guardian::Guardian;
use crate::p384::messages::{BackupRequestMessage, BackupResponseMessage, RecoveryDataMessage, RecoveryRequest, RecoveryResponse};
use crate::p384::params::Params;
use crate::p384::utils::{gen_key_pair, point_to_scalar};
use crate::p384::wallet_owner::WalletOwner;
use tokio::sync::Mutex as TokioMutex;
use tokio::time::{sleep, Duration};

pub async fn run_loop(){

    // Initialize the logger
    env_logger::init();

    // Generate key pair
    let (sk, pk) = gen_key_pair();

    // Get the command-line arguments
    let args: Vec<String> = env::args().collect();
    let user_type = &args[1];

    println!("Running as: {}", user_type);

    match user_type.as_str() {
        "wallet_owner" => run_wallet_owner(args, sk, pk).await,
        "guardian" => run_guardian(args, sk, pk).await,
        _ => {
            println!("Invalid user type. Use 'wallet_owner' or 'guardian'.");
            exit(1);
        }
    }

}

// Main function for the Wallet Owner
async fn run_wallet_owner(args: Vec<String>, sk: Scalar, pk: AffinePoint) {
    let duration_total_time;
    let duration_create_recovery;
    let pk_bytes = pk.to_bytes().to_vec();

    let (params, guardian_addrs) = parse_wallet_owner_args(&args);
    let mut wallet_owner = WalletOwner{sk, pk};
    let backup_req_msg = BackupRequestMessage{
        n: params.n,
        t: params.t,
        wallet_owner_pk: pk_bytes.clone(),
    };

    let mut handles = Vec::new();
    let points = Arc::new(Mutex::new(Vec::new()));
    let mut streams = Vec::with_capacity(params.n as usize);

    // Establish connections before the loop
    for guardian_addr in &guardian_addrs {
        let stream = TcpStream::connect(guardian_addr).await.unwrap();
        streams.push(Arc::new(TokioMutex::new(stream)));
    }

    let start_total_time = Instant::now();
    for (i, stream) in streams.iter().enumerate() {

        let backup_req_msg = backup_req_msg.clone();
        let points = Arc::clone(&points);
        let stream = Arc::clone(&stream);

        let handle = tokio::spawn(async move {
            // Lock the stream and get access to the TcpStream
            let mut stream = stream.lock().await;
            //send backup_req_msg to all guardians
            let (reader, mut writer) = stream.split();
            let backup_req_msg_json =  serde_json::to_vec(&backup_req_msg.clone()).unwrap();
            writer.write_all(&backup_req_msg_json).await.unwrap();
            writer.flush().await.unwrap();

            //receive backup data
            let mut buff_reader = BufReader::new(reader);
            debug!("WalletOwner waiting for backup from guardian {}", i);
            let mut buff = [0u8;1024];
            let result = buff_reader.read(&mut buff).await.unwrap();
            let backup_response_msg: BackupResponseMessage = serde_json::from_slice(&buff[..result]).unwrap();
            debug!("WalletOwner received: BackupResponseMsg");
            let pki = AffinePoint::from_bytes(CompressedPoint::from_slice(&backup_response_msg.pki)).unwrap();

            let yi_bytes: [u8;48] = backup_response_msg.yi.try_into().expect("scalar size not 48 bytes");
            let yi = Scalar::from_repr(FieldBytes::from(yi_bytes)).unwrap();

            let mut points = points.lock().unwrap();
            points.push((pki,yi));

        });

        handles.push(handle);
    }

    // Await all the spawned tasks to finish
    for handle in handles{
        handle.await.unwrap();
    }

    // Clone the points vector to pass to create_recovery
    let points_copy = {
        let points = points.lock().unwrap();
        points.clone()  // Clone the vector inside the Mutex
    };

    let start_time_create_recovery = Instant::now();
    let res = wallet_owner.create_backup(&params, &points_copy);
    duration_create_recovery = (Instant::now() - start_time_create_recovery).as_micros();

    if let Ok(w) = res{
        let mut w_ser = Vec::new();
        for point in &w{
            let x_ser = point.0.to_bytes().to_vec();
            let y_ser = point.1.to_bytes().to_vec();
            w_ser.push((x_ser, y_ser));
        }

        let recovery_data_msg = RecoveryDataMessage{
            n: params.n,
            t: params.t,
            w: w_ser,
            wallet_owner_pk: pk_bytes.clone(),
        };

        let mut handles = Vec::new();

        // send recovery_data_msg to all nodes
        for stream in streams.clone() {

            let recovery_data_msg = recovery_data_msg.clone();
            let handle = tokio::spawn(async move {
                // Lock the stream and get access to the TcpStream
                let mut stream = stream.lock().await;
                let (_reader, mut writer) = stream.split();
                let recovery_data_msg_json = serde_json::to_vec(&recovery_data_msg.clone()).unwrap();
                writer.write_all(&recovery_data_msg_json).await.unwrap();
                writer.flush().await.unwrap();
                debug!("WalletOwner sent RecoveryData to guardian: {} bytes", recovery_data_msg_json.len())
            });

            handles.push(handle);
        }

        // Await all the spawned tasks to finish
        for handle in handles{
            handle.await.unwrap();
        }

        duration_total_time = (Instant::now() - start_total_time).as_micros();
        sleep(Duration::from_secs(1)).await;

        let start_time_recovery_req = Instant::now();
        let recovery_req = RecoveryRequest{ wallet_owner_pk: pk_bytes.clone() };

        let mut handles = Vec::new();
        let w_clone = Arc::new(Mutex::new(w.clone()));
        // send recovery_data_msg to all nodes
        for stream in streams {

            let w_clone = Arc::clone(&w_clone);

            let recovery_req_msg = recovery_req.clone();
            let handle = tokio::spawn(async move {
                // Lock the stream and get access to the TcpStream
                let mut stream = stream.lock().await;
                let (reader, mut writer) = stream.split();
                let recovery_req_msg_json = serde_json::to_vec(&recovery_req_msg.clone()).unwrap();
                writer.write_all(&recovery_req_msg_json).await.unwrap();
                writer.flush().await.unwrap();
                debug!("WalletOwner sent RecoveryRequestMsg to guardian");

                let mut buff_reader = BufReader::new(reader);
                let mut buff = [0u8;1024];
                let result = buff_reader.read(&mut buff).await.unwrap();
                let recovery_response_msg: RecoveryResponse = serde_json::from_slice(&buff[..result]).unwrap();
                debug!("WalletOwner received RecoveryRsponseMsg");

                let pki = AffinePoint::from_bytes(CompressedPoint::from_slice(&recovery_response_msg.pki)).unwrap();
                let yi_bytes: [u8;48] = recovery_response_msg.yi.try_into().expect("scalar size not 48 bytes");
                let yi = Scalar::from_repr(FieldBytes::from(yi_bytes)).unwrap();

                let mut w = w_clone.lock().unwrap();
                w.push((point_to_scalar(&pki), yi));

            });

            handles.push(handle);
        }

        // Await all the spawned tasks to finish
        for handle in handles{
            handle.await.unwrap();
        }

        let final_w = Arc::try_unwrap(w_clone)
            .expect("More than one reference to the Arc still exists")
            .into_inner()
            .expect("Failed to unlock the Mutex");
        let start_time_recovery_req_compute = Instant::now();
        let _recovered_sk = wallet_owner.recover_key(&params,&final_w).unwrap();
        let duration_time_recovery_req_compute = (Instant::now()-start_time_recovery_req_compute).as_micros();
        let duration_time_recovery_req = (Instant::now()-start_time_recovery_req).as_micros();

        //info!("Wallet Owner recovery shares creation time: {:?} micro sec", duration_create_recovery);
        info!("Key backup: {:?} micro sec", duration_total_time);
        //info!("WalletOwner compute time for key recovery: {:?} micro sec", duration_time_recovery_req_compute);
        info!("Key recovery: {:?} micro sec", duration_time_recovery_req);

    }
    else {
        println!("Error while creating recovery");
        exit(0);
    }
}

// Main function for the Guardian
async fn run_guardian(args: Vec<String>, sk: Scalar, pk: AffinePoint) {
    let pk_bytes = pk.to_bytes().to_vec();
    let guardian: Guardian<Sha384> = Guardian{
        sk,
        pk: pk.clone(),
        // in actual deployment, password should be taken as input from the guardian
        // there should be some checks to ensure password is strong enough
        password: Vec::from("test-password"),
        _phantom: std::marker::PhantomData,
    };

    let guardian_addr = args[3].clone();
    let listener = TcpListener::bind(guardian_addr).await.unwrap();

    debug!("Guardian waiting for WalletOwner...");
    let (mut socket, _) = listener.accept().await.unwrap();
    debug!("WalletOwner connection received");

    let (reader, mut writer) = socket.split();

    let mut buff_reader = BufReader::new(reader);

    //wait for backup_req_msg
    let mut buff = [0u8;1024];
    let result = buff_reader.read(&mut buff).await.unwrap();
    let backup_req_msg : BackupRequestMessage = serde_json::from_slice(&buff[..result]).unwrap();

    debug!("Guardian received BackupRequestMsg");

    let wallet_owner_pk = AffinePoint::from_bytes(CompressedPoint::from_slice(&backup_req_msg.wallet_owner_pk)).unwrap();
    let start_time_create_share = Instant::now();
    let yi = guardian.create_share(&wallet_owner_pk);
    let duration_create_share = (Instant::now() - start_time_create_share).as_micros();

    let yi_bytes = yi.to_bytes().to_vec();

    let backup_response_msg = BackupResponseMessage{ pki: pk_bytes.clone(), yi: yi_bytes};

    //send backup_response_msg

    let backup_response_msg_json = serde_json::to_vec(&backup_response_msg).unwrap();
    writer.write_all(&backup_response_msg_json).await.unwrap();
    writer.flush().await.unwrap();

    debug!("Guardian sent BackupResponseMsg");

    // wait for recovery_data_msg
    let mut buff = [0u8;10240];
    let result = buff_reader.read(&mut buff).await.unwrap();
    //info!("Guardian received RecoveryDataMsg: {:?}", &buff[..result]);
    debug!("Guardian received RecoveryDataMsg");

    let _recovery_data_msg : RecoveryDataMessage = serde_json::from_slice(&buff[..result]).unwrap();

    //wait for backup_req_msg
    let mut buff = [0u8;1024];
    let result = buff_reader.read(&mut buff).await.unwrap();
    let recovery_req_msg : RecoveryRequest = serde_json::from_slice(&buff[..result]).unwrap();
    let wallet_owner_pk = AffinePoint::from_bytes(CompressedPoint::from_slice(&recovery_req_msg.wallet_owner_pk)).unwrap();
    let yi = guardian.create_share(&wallet_owner_pk);
    let yi_bytes = yi.to_bytes().to_vec();
    let recovery_response_msg = RecoveryResponse{ pki: pk_bytes.clone(), yi: yi_bytes};

    let recovery_response_msg_json = serde_json::to_vec(&recovery_response_msg).unwrap();
    writer.write_all(&recovery_response_msg_json).await.unwrap();
    writer.flush().await.unwrap();
    info!("Guardian share_creation time: {:?} micro sec", duration_create_share);

}

// Parse command-line arguments for the Wallet Owner
fn parse_wallet_owner_args(args: &[String]) -> (Params, Vec<String>) {

    let threads = &args[3];
    let num_threads: usize = threads.parse::<usize>().unwrap();
    // Set the number of threads to run
    ThreadPoolBuilder::new().num_threads(num_threads).build_global().unwrap();

    let n = args[4].parse().unwrap();
    let t = args[5].parse().unwrap();
    let params = Params { n, t };

    let guardian_addrs = args[6 as usize..(6 + n) as usize]
        .iter()
        .cloned()
        .collect::<Vec<String>>();

    (params, guardian_addrs)
}