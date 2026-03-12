use std::collections::HashMap;

#[derive(serde::Serialize)]
pub struct Tool {
    #[serde(rename = "type")]
    type_: String,
    function: Function,
}

impl Tool {
    pub fn read() -> Self {
        Tool {
            type_: "function".into(),
            function: Function {
                name: "read".to_string(),
                description: Some("Read and return the contents of a file".into()),
                parameters: Parameters {
                    type_: "object".into(),
                    properties: [(
                        "file_path".to_string(),
                        FunctionArg {
                            type_: "string".into(),
                            description: "The path to the file to read".into(),
                        },
                    )]
                    .into(),
                    required: vec!["file_path".into()],
                },
            },
        }
    }
}

#[derive(serde::Serialize)]
struct Function {
    name: String,
    description: Option<String>,
    parameters: Parameters,
}

#[derive(serde::Serialize)]
struct Parameters {
    #[serde(rename = "type")]
    type_: String,
    properties: HashMap<String, FunctionArg>,
    required: Vec<String>,
}

#[derive(serde::Serialize)]
struct FunctionArg {
    #[serde(rename = "type")]
    type_: String,
    description: String,
}
