use solana_sdk::signature::{Keypair, Signer};

fn main() {
    let keypair = Keypair::new();
    let pubkey = keypair.pubkey();
    let secret_bytes = keypair.to_bytes();
    
    println!("=== NEW SOLANA WALLET GENERATED ===");
    println!("Public Key: {}", pubkey);
    println!("\nPrivate Key (byte array - add to .env):");
    println!("[{}]", secret_bytes.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(","));
    
    println!("\n=== INSTRUCTIONS ===");
    println!("Add this to your .env file:");
    println!("WALLET_PRIVATE_KEY=[{}]", secret_bytes.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(","));
}
