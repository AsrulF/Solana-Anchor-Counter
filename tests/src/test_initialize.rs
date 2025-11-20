use std::str::FromStr;
use std::rc::Rc;

use anchor_client::{
    Client, Cluster, anchor_lang::system_program, solana_sdk::{
        commitment_config::CommitmentConfig, pubkey::Pubkey, signature::read_keypair_file, signer::Signer,
    }
};

#[test]
fn test_initialize() {
    let program_id = "AiFwWBUHtS1bZCjQmm7CHGqnpMCbF7m6idKD8FweBgdb";
    let anchor_wallet = std::env::var("ANCHOR_WALLET").unwrap_or("/home/daus/.config/solana/id.json".to_string());
    let payer = Rc::new(read_keypair_file(&anchor_wallet).expect("Wallet not found!"));

    let client = Client::new_with_options(Cluster::Localnet, payer.clone(), CommitmentConfig::confirmed());
    let program_id = Pubkey::from_str(program_id).unwrap();
    let program = client.program(program_id).unwrap();

    let (counter_pda, bump) = Pubkey::find_program_address(&[b"my-counter"], &program.id());

    println!("Counter PDA: {}", counter_pda);
    println!("Bump: {}", bump);

    // Initialization
    let tx_sig = program
        .request()
        .accounts(hello_anchor::accounts::Initialize{
            new_account: counter_pda,
            signer: payer.pubkey(),
            system_program: system_program::ID,
        })
        .args(hello_anchor::instruction::Initialize {data: 999})
        .send()
        .expect("Initialize failed");

    println!("Initialize success!, Tx: {}", tx_sig);

    // Increment
    let tx_sig = program
        .request()
        .accounts(hello_anchor::accounts::Update{
            new_account: counter_pda,
            signer: payer.pubkey(),
        })
        .args(hello_anchor::instruction::Increment {amount: 150})
        .send()
        .expect("Increment failed");

    println!("Increment success!, Tx: {}", tx_sig);

    // Decrement
    let tx_sig = program
        .request()
        .accounts(hello_anchor::accounts::Update {
            new_account: counter_pda,
            signer: payer.pubkey(),
        })
        .args(hello_anchor::instruction::Decrement {amount: 120})
        .send()
        .expect("Decrement failed");

    println!("Decrement success!, Tx: {}", tx_sig);

    // Close, sol return
    let tx_sig = program
        .request()
        .accounts(hello_anchor::accounts::Close{
            new_account: counter_pda,
            authority: payer.pubkey(),
        })
        .args(hello_anchor::instruction::Close)
        .send()
        .expect("Close account failed");

    println!("Close account success!, sol returned to wallet! Tx: {}", tx_sig);
}
