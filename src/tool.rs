use serde_json::json;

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
                name: "Read".to_string(),
                description: Some("Read and return the contents of a file".into()),
                parameters: Parameters {
                    type_: "object".into(),
                    properties: json!({
                        "file_path":{
                            "type": "string",
                            "description": "The path to the file to read",
                        }
                    }),
                    required: vec!["file_path".into()],
                },
            },
        }
    }
    pub fn write() -> Self {
        Tool {
            type_: "function".into(),
            function: Function {
                name: "Write".to_string(),
                description: Some("Read and return the contents of a file".into()),
                parameters: Parameters {
                    type_: "object".into(),
                    properties: json!({
                    "file_path": {
                      "type": "string",
                      "description": "The path of the file to write to"
                    },
                    "content": {
                      "type": "string",
                      "description": "The content to write to the file"
                    }}),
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
    properties: serde_json::Value,
    required: Vec<String>,
}
