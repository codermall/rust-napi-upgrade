use napi_derive::napi;
use napi::bindgen_prelude::*;
use std::process::Command;

mod package_manager;
mod config;

#[napi]
pub async fn run() -> Result<()> {
		// 获取配置文件
		let config = config::Config::from_file("config.json").unwrap();
		// 初始化package管理器
		let mut package_manager = package_manager::PackageManager::new(config);
		// anyhow::Result 的处理不符合 napi::Result<T, napi::Error> 的要求，需要转换一下
		package_manager.load_package("package.json").await.map_err(|e| {
			  Error::new(
						Status::GenericFailure,
						format!("处理依赖信息失败: {}", e),
				)
		})?;
    
    let upgrade_packages = package_manager.packages();
    // 获取所有需要更新的包
    let upgrade_packages = upgrade_packages.values().filter(|pkg| {
        pkg.need_upgrade()
    }).collect::<Vec<_>>();
    
    if upgrade_packages.is_empty() {
        println!("没有需要升级的包");
        return Ok(());
    }
    
    println!("需要升级的包: ");
    for package in &upgrade_packages {
        println!("{}: {} -> {}",
            package.name,
            package.current_version,
            package.latest_version
        )
    }
    
    let upgrade_packages_names = upgrade_packages.iter().map(|pkg| {
        pkg.name.as_str()
    }).collect::<Vec<_>>();

		println!("开始升级包: {:?}", upgrade_packages_names);
    
    // TODO 执行npm命令
		let status = Command::new("npm")
				.args(["install"])
				.args(upgrade_packages_names)
				.status()
				.map_err(|e| Error::new(
						Status::GenericFailure,
						format!("执行 npm 命令失败: {}", e),
				))?;

		if !status.success() {
				return Err(Error::new(
						Status::GenericFailure,
						format!("npm install 执行失败: {:?}", status),
				));
		}
    
    Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use tempfile::NamedTempFile;

	#[tokio::test]
	async fn test_run() -> Result<()> {
		run().await?;
		Ok(())
	}
}