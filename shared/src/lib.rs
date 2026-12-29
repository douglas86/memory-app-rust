use rkyv::{Archive, Deserialize, Serialize};

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct TransferData {
    pub id: [u8; 16],
    pub title: String,
    pub image: Vec<u8>,
    pub description: String,
    pub tags: Vec<String>,
    pub created_at: i64,
}

// convert from inputted data to bytes to send over the wire as zero copy framework
pub fn to_bytes(data: TransferData) -> Result<Vec<u8>, String> {
    let z = rkyv::to_bytes::<rkyv::rancor::Error>(&data).map_err(|error| error.to_string())?;
    Ok(Vec::from(z))
}

// convert zero copy bytes to usable data for storing
pub fn from_bytes(data: &[u8]) -> Result<TransferData, String> {
    let archived = rkyv::from_bytes::<TransferData, rkyv::rancor::Error>(data)
        .map_err(|error| error.to_string())?;
    Ok(archived)
}
