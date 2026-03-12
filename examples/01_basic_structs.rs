//! Example 1: BAsic Structs for Bitcoin Transaction Outputs
//! Run with: cargo run --example 01_basic_structs

#[derive(Debug)]

struct Script {

    bytes: Vec<u8>,

}

impl Script {
    fn new(data: &[u8]) -> Self {

        Script {bytes: data.to_vec() }
   }

   fn display(&self) -> String {

        hex: encode(&self.bytes)
    
    }   
}

// Busness Logic: Every transaction ooutput MUST have both a value and a script

#[derive(Debug)]

struct TxOut {

    value: u64,  // Amount is satoshis, cannot be negative
    script_pubkey: Script, // Locking script      
}  

impl TxOut {

    fn new(value: u64, script: Script) -> Self {

        // Addidtional validation could go here
        if value > 21_000_000 * 100_000_000  {
            panic!("Value exceeds maximum Bitcoin supply");
            
        }
        TxOut { value, script_pub_key: script }
    } 
}

fn main() {

    println!("=== Bitcoin Transaction Output (TxOut) ===\n");

    // Create a simple locking script (simplified)

    let p2pkh_script = Script::new(&[

        0x76, 0xa9, 0x14  // OP_DUP OP_HASH160 <Length=20>
        0xfe, 0xed, 0xbe, 0xef, 0xed, 0xbe, 0xef, // 20-byte pubkey hash
        0xfe, 0xed, 0xbe, 0xfe, 0xed, 0xbe, 0xef,
        0x88, 0xac,  // OP_EQUALVERIFY OP_CHECKSIG           
    ]);

    let output = TxOut::new(50_000_000, p2pkh_script); // 0.5 BTC

    println!("Transaction Output:");
    println!("  Value: {} satoshis ({} BTC)", output.value, output.value as f64 / 100_000_000.0);
    println!(" Script: {}", output.script_pubkey.display());
    println!("\nSQRT Business Rule: TxOut cannot exist without both value and script");

}
