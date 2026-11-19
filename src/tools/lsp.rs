use std::{collections::HashMap, env::current_dir, fs, path::PathBuf};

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
                    "description": "Returns the file, line, and character where a symbol is defined, and supports finding references to a symbol.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                        "operation": {
                            "type": "string",
                            "enum": ["goToDefinition","findReferences"]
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

        match parameters.operation.as_str() {
            "goToDefinition" => {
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

                let url = serde_json::from_value::<Url>(response["uri"].take())
                    .context("Failed to parse uri")?;

                anyhow::ensure!(url.scheme() == "file", "Uri scheme should be file");

                let absolute_file_path = url.to_file_path().unwrap();

                let file_path = absolute_file_path.strip_prefix(&working_dir)?;

                let line = response["range"]["start"]["line"]
                    .as_u64()
                    .context("language server response missing line number")?;
                let character = response["range"]["start"]["character"]
                    .as_u64()
                    .context("language server response missing character number")?;

                Ok(format!(
                    "Defined in {}:{}:{}",
                    file_path.display(),
                    line + 1,
                    character + 1
                ))
            }
            "findReferences" => {
                let  response = self.client.call(
                    "request",
                    &json!(
                        {
                        "method": "textDocument/references",
                        "params": {
                            "textDocument": { "uri": uri },
                            "position": { "line": parameters.line - 1, "character": parameters.character - 1 },
                            "context": { "includeDeclaration": true }
                        }
                        }
                    ),
                )?;
                let references = response
                    .as_array()
                    .context("Bad language server response")?;

                if references.is_empty() {
                    return Ok("No references found.".into());
                }

                let mut map: HashMap<PathBuf, Vec<String>> = HashMap::new();

                for reference in references {
                    let url = Url::parse(reference["uri"].as_str().unwrap())?;
                    let absolute_file_path = url.to_file_path().unwrap();

                    let file_path = absolute_file_path.strip_prefix(&working_dir)?;
                    let line = reference["range"]["start"]["line"]
                        .as_u64()
                        .context("language server response missing line number")?;
                    let character = reference["range"]["start"]["character"]
                        .as_u64()
                        .context("language server response missing character number")?;

                    map.entry(file_path.into())
                        .or_insert_with(Vec::new)
                        .push(format!("\tLine {}:{}\n", line + 1, character + 1));
                }
                let mut answer = format!(
                    "Found {} references across {} files:\n\n",
                    references.len(),
                    map.len()
                );

                for (path, lines) in map {
                    answer.push_str(&format!("{}:", path.display()));
                    for line in lines {
                        answer.push_str(&line);
                    }
                }

                Ok(answer)
            }
            _ => Ok("LSP operation is not implemented yet".into()),
        }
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
