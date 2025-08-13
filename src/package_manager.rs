use std::collections::{HashMap, HashSet};
use serde::Deserialize;
use std::fs;
use anyhow::Result;
use crate::config::Config;

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
struct PackageJson {
    dependencies: Option<HashMap<String, String>>,
    dev_dependencies: Option<HashMap<String, String>>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Package {
    pub name: String,
    pub current_version: String,
    pub latest_version: String,
    dependencies: HashMap<String, String>,
}

impl Package {
    pub fn new(name: String, current_version: String, latest_version: String) -> Package {
        Package {
            name,
            current_version,
            latest_version,
            dependencies: HashMap::new(),
        }
    }

    pub fn need_upgrade(&self) -> bool {
        // 移除版本号管理信息
        let clean_current = self.current_version
            .trim()
            .trim_start_matches(|c: char| { !c.is_ascii_digit() && c != '.'});

        let clean_latest = self.latest_version
            .trim()
            .trim_start_matches(|c: char| { !c.is_ascii_digit() && c != '.'});

        if let (Ok(current), Ok(latest)) = (
            semver::Version::parse(clean_current),
            semver::Version::parse(clean_latest),
        ) {
            // TODO 是否忽略预发布版本
            current < latest
        } else {
            false
        }
        
    }
}


#[derive(Default, Debug)]
pub struct PackageManager {
    packages: HashMap<String, Package>,
    processes: HashSet<String>,
    config: Config,
}

impl Clone for PackageManager {
    fn clone(&self) -> Self {
        PackageManager {
            packages: self.packages.clone(),
            processes: self.processes.clone(),
            config: Config::default(),
        }
    }
}

impl PackageManager {
    pub fn new(config: Config) -> PackageManager {
        PackageManager {
            packages: HashMap::new(),
            processes: HashSet::new(),
            config,
        }
    }

    pub async fn load_package(&mut self, file_path: &str) -> Result<()> {
        let package_json_str = fs::read_to_string(file_path)?;
        let package_json = serde_json::from_str::<PackageJson>(&package_json_str)?;

        if let Some(dependencies) = package_json.dependencies {
            for (name, version) in dependencies {
                // 包收集
                self.add(name, version).await?;
            }
        }

        if let Some(dev_dependencies) = package_json.dev_dependencies {
            for (name, version) in dev_dependencies {
                self.add(name, version).await?;
            }
        }

        Ok(())
    }

    async fn add(&mut self, name: String, current_version: String,) -> Result<()> {
        if self.processes.contains(&name) {
            return Ok(());
        }
        // 缓存管理 - 处理过的包不重复处理
        self.processes.insert(name.clone());

        // 这里针对的是每一个单独的包，再进行创建对象的时候，需要决定这个包是否需要被更新(收集校验更新)
        if self.filter_package_name(&name).unwrap() {
            // 这里需要构建包结构体，需要获取到最新版本
            let latest_version = self.latest_version(&name).await?;

            let package = Package::new(name.clone(), current_version, latest_version);
            // TODO package.dependencies 未做处理

            self.packages.insert(name, package);
        }

        Ok(())
    }

    fn filter_package_name(&mut self, name: &String,) -> Result<bool> {
        let filter_names = &self.config.filter_names;
        // 排除的优先级高
        if filter_names.contains(name) {
            return Ok(false);
        }
        // 包含
        let dep_names = &self.config.dep_names;
        if dep_names.contains(name) {
            return Ok(true);
        }
        Ok(false)
    }

    async fn latest_version(&mut self, package_name: &String) -> Result<String> {
        let url = format!("https://registry.npmjs.org/{}/latest", package_name);
        let response = reqwest::get(url).await?;
        // 解析 JSON 响应
        let json = response.json::<serde_json::Value>().await?;
        // 获取到版本，如果为None ，则给一个默认值 0.0.0
        Ok(json["version"].as_str().unwrap_or("0.0.0").to_string())
    }
    
    pub fn packages(&self) -> HashMap<String, Package> {
        self.packages.clone()
    }
}

mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    #[test]
    fn test_init_package_manager() {
        let config = Config::default();
        let mut package_manager = PackageManager::new(config);
        assert!(package_manager.packages.is_empty());
        assert!(package_manager.processes.is_empty());
    }

    #[tokio::test]
    async fn test_load_package_json_content() -> Result<()> {
        // 创建临时文件
        let json = r#"{
            "name": "sdk-name",
            "version": "10.0.0",
            "dependencies": {
                "vue": "^3.0.0",
                "react": "19.0.0"
            },
            "devDependencies": {
                "vite": "^7.0.0"
            }
        }"#;

        let mut file = NamedTempFile::new()?;
        write!(file, "{}", json);

        let config = Config::default();

        let mut package_manager = PackageManager::new(config);
        let package_json = package_manager.load_package(file.path().to_str().unwrap()).await?;
        // unwrap() 会取走内部的所有权留下None，所以这里我们使用 as_ref()，将 Option<T> 转换为 Option<&T>
        // as_ref() 的作用 相当于：
        // match &self.dependencies {
        //     Some(value) => Some(&value), // 只借用不获取所有权
        //     None => None,
        // }

        // let dependencies = package_json.dependencies.as_ref().unwrap();
        // assert_eq!(dependencies.get("vue").unwrap(), "^3.0.0");
        // assert_eq!(dependencies.get("react").unwrap(), "19.0.0");
        // let dev_dependencies = package_json.dev_dependencies.as_ref().unwrap();
        // assert_eq!(dev_dependencies.get("vite").unwrap(), "^7.0.0");
        // println!("package_json: {:?}", package_json);
        Ok(())
    }
    
    #[tokio::test]
    async fn test_collect_packages() -> Result<()> {
        let json_package = r#"{
            "name": "sdk-name",
            "version": "10.0.0",
            "dependencies": {
                "vue": "^3.0.0",
                "react": "19.0.0",
                "@ardc/ad-manager-trade": "^1.0.1-beta.1"
            },
            "devDependencies": {
                "vite": "^7.0.0"
            }
        }"#;
        let json_config = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"],
            "others": ["someone"]
        }"#;
        
        
        let mut file_config = NamedTempFile::new()?;
        write!(file_config, "{}", json_config);
        let config = Config::from_file(file_config.path().to_str().unwrap())?;

        let mut file_package_json = NamedTempFile::new()?;
        write!(file_package_json, "{}", json_package);
        
        let mut package_manager = PackageManager::new(config);
        
        package_manager.load_package(file_package_json.path().to_str().unwrap()).await?;
        
        let packages = package_manager.packages();
        
        println!("packages: {:?}", packages);
        
        // assert_eq!(packages.len(), 2);
        
        Ok(())
    }
    
    #[tokio::test]
    async fn test_need_upgrade_packages() -> Result<()> {
        let json_package  = r#"{
            "name": "sdk-name",
            "version": "10.0.0",
            "dependencies": {
                "vue": "^3.0.0",
                "react": "19.0.0",
                "@ardc/ad-manager-trade": "^1.0.1-beta.1"
            },
            "devDependencies": {
                "vite": "^7.0.0"
            }
        }"#;
        let json_config = r#"{
            "depNames": ["vue"],
            "filterNames": ["react"],
            "others": ["someone"]
        }"#;
        
        let mut file_config = NamedTempFile::new()?;
        write!(file_config, "{}", json_config);
        let config = Config::from_file(file_config.path().to_str().unwrap())?;
        
        let mut file_package_json = NamedTempFile::new()?;
        write!(file_package_json, "{}", json_package);
        
        let mut package_manager = PackageManager::new(config);
        // 加载包
        package_manager.load_package(file_package_json.path().to_str().unwrap()).await?;
        // 获取收集到的所有包
        let upgrade_packages = package_manager.packages();
        let upgrade_packages = upgrade_packages.values().filter(|pkg| {
            pkg.need_upgrade()
        }).collect::<Vec<_>>();
        
        println!("packages: {:?}", upgrade_packages);
        
        Ok(())
    }
    
    #[test]
    fn test_package_need_upgrade() -> Result<()> {
        let package1 = Package::new(
            "test-package".to_string(),
            "1.1.1".to_string(),
            "1.2.1".to_string(),
        );
        let is_upgrade = package1.need_upgrade();
        assert!(is_upgrade);
        
        let package2 = Package::new(
            "test-package".to_string(),
            "1.1.1".to_string(),
            "1.0.1".to_string(),
        );
        let not_upgrade = package2.need_upgrade();
        assert!(!not_upgrade);
        
        // TODO 测试预发布版本
        
        Ok(())
    }
}