use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

structstruck::strike! {
    #[structstruck::each[derive(Deserialize, Debug)]]
    pub struct QueryResponse {
        pub results: HashMap<String, pub struct Result {
            pub frames: Vec<pub struct Frame {
                pub schema: pub struct Schema {
                    pub fields: Vec<pub struct Field {
                        pub name: String,
                    }>
                },
                pub data: pub struct Data {
                    pub values: Vec<Vec<Value>>,
                },
            }>,
        }>,
    }
}

structstruck::strike! {
    #[structstruck::each[derive(Serialize, Deserialize, Debug)]]
    pub struct UserResponse {
        pub login: String,
        pub name: String
    }
}
