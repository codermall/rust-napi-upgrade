use serde::Deserialize;
use std::fs;
use anyhow::Context;
use anyhow::Result;


// #[serde(deny_unknown_fields)]  // 拒绝未知字段; （默认行为是其余字段会自动忽略）
#[derive(Debug, Deserialize, Default, PartialEq)]
pub struct Config {
    #[serde(rename = "depNames")]
    pub dep_names: Vec<String>,
    #[serde(rename = "filterNames", default = "default_filters")]
    pub filter_names: Vec<String>,
}

pub fn default_filters() -> Vec<String> {
    vec!["react".to_string()]
}

impl Config {
    pub fn from_file(path: &str) -> Result<Config> {
        let content = fs::read_to_string(path).with_context(|| format!("加载配置文件失败: {}", path))?;
        let config = serde_json::from_str::<Config>(&content).with_context(|| format!("解析 json 失败: {}", path))?;

        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_valid_config() {
        let json = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"]
        }"#;

        let mut file = NamedTempFile::new().unwrap();
        write!(file, "{}", json).unwrap();

        let config = Config::from_file(file.path().to_str().unwrap()).unwrap();

        assert_eq!(config.dep_names, vec!["vue"]);
        assert_eq!(config.filter_names, vec!["react"]);
    }

    #[ignore]
    #[test]
    fn test_reject_unkonwn_fields() -> Result<()> {
        let json = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"],
            "others": ["someone"]
        }"#;

        let result = serde_json::from_str::<Config>(json);
        assert!(result.is_err());

        let err = result.unwrap_err();

        assert!(err.to_string().contains("unknown field"));

        // assert_eq!()
        Ok(())
    }
    
    #[test]
    fn test_ignore_unknown_field() -> Result<()> {
        let json = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"],
            "others": ["someone"]
        }"#;
        
        let mut file = NamedTempFile::new().unwrap();
        write!(file, "{}", json).unwrap();
        
        let config = Config::from_file(file.path().to_str().unwrap()).unwrap();
        
        // 本身存在的字段
        assert_eq!(config.dep_names, vec!["vue"]);
        assert_eq!(config.filter_names, vec!["react"]);
        
        // 是否存在其他字段
        assert_eq!(config, Config { dep_names: vec!["vue".to_string()], filter_names: vec!["react".to_string()] });
       
        let result = serde_json::from_str::<Config>(&json).unwrap();
        
        assert_eq!(result, config);
        
        Ok(())
    }

    #[test]
    fn test_should_defalut_filters() -> Result<()> {
        // 测试默认值
        let json = r#"{"depNames": ["vue"]}"#;
        let mut file = NamedTempFile::new().unwrap();

        write!(file, "{}", json).unwrap();

        let config = Config::from_file(file.path().to_str().unwrap()).unwrap();

        assert_eq!(config.dep_names, vec!["vue"]);
        // 默认值 vec!["react"]
        assert_eq!(config.filter_names, vec!["react"]);
        Ok(())
    }

    #[test]
    fn test_resolve_unkonwn_fields() -> Result<()> {
        let json = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"],
            "others": ["someone"]
        }"#;
        Ok(())
    }
}