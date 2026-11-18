use std::{env::current_dir, fs, path::PathBuf};

use anyhow::Context;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;
use url::Url;

use crate::{
    lsp_client::LspClient,
    tools::{Tool, ToolContext},
};

pub struct LspTool {
    pub client: LspClient,
}

#[async_trait]
impl Tool for LspTool {
    fn name(&self) -> &str {
        "LSP"
    }

    fn schema(&self) -> serde_json::Value {
        json!(
            {
                "type": "function",
                "function": {
                    "name": "LSP",
                    "description": "Returns the file, line, and character where a symbol is defined.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                        "operation": {
                            "type": "string",
                            "enum": ["goToDefinition"]
                        },
                        "filePath": {
                            "type": "string",
                            "description": "Absolute path, or a path relative to the agent's current working directory."
                        },
                        "line": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "1-based line number of the symbol."
                        },
                        "character": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "1-based character offset in UTF-16 code units (same as character count for ASCII)."
                        }
                        },
                        "required": ["operation", "filePath", "line", "character"]
                    }
                }
            }
        )
    }

    async fn execute(
        &self,
        input: serde_json::Value,
        _ctx: &ToolContext,
    ) -> anyhow::Result<String> {
        let parameters = serde_json::from_value::<Parameters>(input)
            .context("Failed to parse the lsp tool paramerter")?;

        let working_dir = current_dir()?;

        let file_path = working_dir.join(parameters.file_path);

        let file_content = fs::read_to_string(&file_path)
            .with_context(|| format!("Failed to read file: {{{}}} content", file_path.display()))?;

        let extention = file_path
            .extension()
            .context("Cannot recognise the file extension")?
            .to_string_lossy();

        let language_id = self
            .client
            .extension_to_language
            .get(&format!(".{extention}"))
            .context("Unknown language")?;

        let uri = Url::from_file_path(file_path).unwrap();

        self.client.call(
            "notify",
            &json!(
            {
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                    "uri": uri,
                    "languageId": language_id,
                    "version": 1,
                    "text": file_content
                    }

                }
            }),
        )?;

        let mut response = self.client.call(
            "request",
            &json!(
            {
                "method": "textDocument/definition",
                "params": {
                    "textDocument": { "uri": uri },
                    "position": { "line": parameters.line - 1, "character": parameters.character - 1 }
                }
            }
            ),
        )?;

        if parameters.operation == "goToDefinition" {
            let url = serde_json::from_value::<Url>(response["uri"].take())
                .context("Failed to parse uri")?;

            anyhow::ensure!(url.scheme() == "file", "Uri scheme shoudld be file");

            let absolute_file_path = url.to_file_path().unwrap();

            let file_path = absolute_file_path.strip_prefix(working_dir)?;

            let line = response["range"]["start"]["line"]
                .as_u64()
                .context("language server response missing line number")?;
            let character = response["range"]["start"]["character"]
                .as_u64()
                .context("language server response missing character number")?;

            return Ok(format!(
                "Defined in {}:{}:{}",
                file_path.display(),
                line + 1,
                character + 1
            ));
        }

        Ok("LSP operation is not implemented yet".into())
    }
}

#[derive(Deserialize)]
#[allow(unused)]
struct Parameters {
    operation: String,
    #[serde(rename = "filePath")]
    file_path: PathBuf,
    line: usize,
    character: usize,
}
