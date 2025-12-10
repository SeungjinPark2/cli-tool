use alloy::hex;
use alloy_signer_local::PrivateKeySigner;
use anyhow::Result;
use clap::{Parser, Subcommand};
use k256::ecdsa::SigningKey;
use k256::elliptic_curve::rand_core::OsRng;
use serde::{Deserialize, Serialize};
use serde_json;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
pub struct KeypairFile {
    pub private_key: String,
    pub address: String,
}

#[derive(Parser, Debug)]
pub struct KeypairCommand {
    #[command(subcommand)]
    pub command: KeypairSubcommand,
}

#[derive(Subcommand, Debug)]
pub enum KeypairSubcommand {
    /// 새로운 키페어를 생성합니다.
    New, // Removed 'path: Option<PathBuf>'
}

// Modified signature to accept home_path
pub async fn handle_keypair_command(
    keypair_command: KeypairCommand,
    home_path: PathBuf,
) -> Result<()> {
    match keypair_command.command {
        KeypairSubcommand::New => {
            // Removed '{ path }'
            // 1. 안전한 난수 생성기로 private key 생성
            let signing_key = SigningKey::random(&mut OsRng);

            // 2. LocalSigner로 wrapping
            let signer = PrivateKeySigner::from(signing_key.clone());

            // 3. private key를 hex 문자열로 얻기
            let priv_hex = hex::encode(signing_key.to_bytes());

            // 4. Ethereum 주소 얻기
            let address = signer.address();
            let address_str = format!("{:?}", address); // 주소를 문자열로 변환

            // 5. KeypairFile 구조체 생성
            let keypair_file = KeypairFile {
                private_key: priv_hex.clone(),
                address: address_str.clone(),
            };

            // 6. JSON으로 직렬화
            let json_string = serde_json::to_string_pretty(&keypair_file)?;

            // 7. 저장할 파일 경로 결정 (using home_path now)
            let mut final_file_path = home_path;
            final_file_path.push("keypair.json");

            // 8. 디렉토리가 없으면 생성 (파일 경로의 부모 디렉토리)
            let parent_dir = final_file_path
                .parent()
                .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;
            fs::create_dir_all(parent_dir)?;

            // 9. 파일에 쓰기
            fs::write(&final_file_path, json_string)?;

            println!(
                "Keypair successfully saved to: {}",
                final_file_path.display()
            );
        }
    }
    Ok(())
}

