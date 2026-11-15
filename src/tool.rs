pub struct Tool;

impl Tool {
    pub fn read() -> serde_json::Value {
        serde_json::from_str(include_str!("../tools/read.json")).unwrap()
    }
    pub fn write() -> serde_json::Value {
        serde_json::from_str(include_str!("../tools/write.json")).unwrap()
    }
    pub fn bash() -> serde_json::Value {
        serde_json::from_str(include_str!("../tools/bash.json")).unwrap()
    }
    pub fn skill() -> serde_json::Value {
        serde_json::from_str(include_str!("../tools/skill.json")).unwrap()
    }
}
