use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupRequestMessage{
    pub n: u16,
    pub t: u16,
    pub wallet_owner_pk: Vec<u8>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupResponseMessage{
    pub pki: Vec<u8>,
    pub yi: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecoveryDataMessage{
    pub n: u16,
    pub t: u16,
    pub w: Vec<(Vec<u8>, Vec<u8>)>,
    pub wallet_owner_pk: Vec<u8>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecoveryRequest{
    pub wallet_owner_pk: Vec<u8>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecoveryResponse{
    pub pki: Vec<u8>,
    pub yi: Vec<u8>,
}