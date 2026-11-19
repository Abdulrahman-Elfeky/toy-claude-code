use anyhow::Context;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::env::current_dir;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;
use url::Url;

pub struct LspClient {
    address: String,
    path: String,
    pub extension_to_language: HashMap<String, String>,
    opened_files: HashMap<PathBuf, u64>,
    shown: HashMap<PathBuf, HashSet<Issue>>,
    cursor: u64,
}

impl LspClient {
    pub fn from_environment() -> anyhow::Result<Option<Self>> {
        if std::env::var_os("CODECRAFTERS_LSP_URL").is_none() {
            return Ok(None);
        }
        Ok(Some(Self::new()?))
    }

    pub fn new() -> anyhow::Result<Self> {
        let url = std::env::var("CODECRAFTERS_LSP_URL")?;
        let local = url
            .strip_prefix("http://127.0.0.1:")
            .context("Expected local LSP transport")?;
        let (port, path) = local.split_once('/').unwrap_or((local, ""));
        let mut client = Self {
            address: format!("127.0.0.1:{port}"),
            path: if path.is_empty() {
                String::new()
            } else {
                format!("/{path}")
            },
            extension_to_language: HashMap::new(),
            opened_files: HashMap::new(),
            shown: HashMap::new(),
            cursor: 0,
        };
        let configuration = client.call("configuration", &serde_json::json!({}))?;
        client.extension_to_language =
            serde_json::from_value(configuration["extensionToLanguage"].clone())?;
        Ok(client)
    }

    pub fn call(&self, action: &str, payload: &Value) -> anyhow::Result<Value> {
        let body = serde_json::to_string(payload)?;
        let mut stream = TcpStream::connect(&self.address)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        write!(
            stream,
            "POST {}/{} HTTP/1.0\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.path,
            action,
            self.address,
            body.len(),
            body
        )?;
        let mut response = String::new();
        stream.read_to_string(&mut response)?;
        let (headers, result) = response
            .split_once("\r\n\r\n")
            .context("Invalid transport response")?;
        if headers.split_whitespace().nth(1) != Some("200") {
            anyhow::bail!(result.to_owned())
        }
        Ok(serde_json::from_str(result)?)
    }

    pub fn open_file(&mut self, path: &Path) -> anyhow::Result<()> {
        if self.opened_files.contains_key(path) {
            return Ok(());
        }

        let file_content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read file: {{{}}} content", path.display()))?;

        let extention = path
            .extension()
            .context("Cannot recognise the file extension")?
            .to_string_lossy();

        let language_id = self
            .extension_to_language
            .get(&format!(".{extention}"))
            .context("Unknown language")?;

        let uri = Url::from_file_path(path).unwrap();

        self.call(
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

        self.opened_files.insert(path.into(), 1);
        Ok(())
    }

    pub fn sync_file(&mut self, path: &Path, content: &str) -> anyhow::Result<()> {
        if !self.opened_files.contains_key(path) {
            return self.open_file(path);
        }

        let uri = Url::from_file_path(path).unwrap();

        let version = self.opened_files.get_mut(path).unwrap();
        *version += 1;
        let version = *version;

        self.call(
            "notify",
            &json!(
            {
                "method": "textDocument/didChange",
                "params": {
                    "textDocument": {
                    "uri": uri,
                    "version": version ,
                    },
                    "contentChanges": [{ "text": content }]

                }
            }),
        )?;

        Ok(())
    }

    pub fn get_diagnostics(&mut self) -> anyhow::Result<String> {
        let res = self.call(
            "notifications",
            &json!(
            {
                "cursor":self.cursor,
                "timeoutMs":0
            }
            ),
        )?;
        self.cursor = res["cursor"].as_u64().unwrap();

        let mut answer = String::new();
        for notification in res["notifications"].as_array().unwrap() {
            if notification["method"]
                .as_str()
                .is_some_and(|m| m == "textDocument/publishDiagnostics")
            {
                let url = Url::parse(notification["params"]["uri"].as_str().unwrap())?;

                let path = url.to_file_path().unwrap();
                let rel_path = path.strip_prefix(current_dir()?)?.to_owned();

                let version = notification["version"].as_u64();

                if version.is_some_and(|v| v < *self.opened_files.get(&path).unwrap()) {
                    continue;
                }

                let diagnostics = notification["params"]["diagnostics"].as_array().unwrap();

                if !diagnostics.is_empty() {
                    let mut issues = Vec::new();
                    for diagnostic in diagnostics {
                        let line = diagnostic["range"]["start"]["line"]
                            .as_u64()
                            .context("language server response missing line number")?
                            + 1;

                        let character = diagnostic["range"]["start"]["character"]
                            .as_u64()
                            .context("language server response missing character number")?
                            + 1;

                        let message = diagnostic["message"].as_str().unwrap().into();

                        issues.push(Issue {
                            line,
                            character,
                            message,
                        });
                    }
                    let prev = self.shown.entry(path).or_default();
                    let fresh: Vec<&Issue> = issues.iter().filter(|&i| !prev.contains(i)).collect();

                    if !fresh.is_empty() {
                        answer.push_str(&format!("{}:\n", rel_path.display()));
                        for i in fresh {
                            answer.push_str(&format!(
                                "\t[Line: {}:{}] {}\n",
                                i.line, i.character, i.message
                            ));
                        }
                        *prev = issues.into_iter().collect();
                    }
                }
            }
        }

        if answer.is_empty() {
            return Ok("".into());
        }

        Ok(format!(
            "<new-diagnostics>The following new diagnostic issues were detected by the language server. \
             Treat them as feedback on your recent edits and fix them:\n\n{}</new-diagnostics>",
            answer
        ))
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Issue {
    line: u64,
    character: u64,
    message: String,
}
