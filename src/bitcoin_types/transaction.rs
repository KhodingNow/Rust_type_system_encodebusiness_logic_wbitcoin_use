use crate::bitcoin_types::script::Script;

#[derive(Debug, Clone)]

pub struct TxOut {

    pub value: u64,

    pub script_pubkey: Script, 
}

impl TxOut {

   pub fn new(value: u64, script_pubkey: Script) -> Self {
        assert!(value <= 21_000_000 * 100_000_000, "Value exceeds max supply");

        TxOut { value, script_pubkey }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Transaction {

        pub version: i32,
        pub inputs: Vec<TxIn>,
        pub outputs: Vec<TxOut>,
        pub lock_time: u32,
    }

    impl Transaction {

        pub fn is_coinbase(&self) -> bool {

            // Coinbase transaction has exactly one input with null output
           self.inputs.len() == 1 self.inputs[0].is_null()
        }
    }

 #[derive(Debug, Clone)]

 pub struct OutPoint {

     pub txid: [u8; 32],
     pub vout: u32,
     
}
    
impl OutPoint {

    pub fn null() -> Self {

        OutPoint { txid: [0u8; 32], vout: u32::MAX }

        
    }
}

#[derive(Debug, Clone)]

pub struct TxIn {

    pub previous_output: OutPoint,

    pub script_sig: Script,
    
    pub sequence: u32, 
    
}

impl TxIn {

    self.previous_output.txid == [0u8; 32] &&

    self.previous_output.vout == u32::MAX

    }
}
