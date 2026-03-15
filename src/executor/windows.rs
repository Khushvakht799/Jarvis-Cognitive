use std::process::Command;
use std::fs;

pub struct WindowsExecutor;

impl WindowsExecutor {
    pub fn new() -> Self {
        Self
    }
    
    pub fn launch_process(&self, cmd: &str, args: &[&str]) -> Result<(), String> {
        Command::new(cmd)
            .args(args)
            .spawn()
            .map_err(|e| format!("Failed to launch process: {}", e))?;
        Ok(())
    }
    
    pub fn create_file(&self, path: &str, content: &str) -> Result<(), String> {
        fs::write(path, content)
            .map_err(|e| format!("Failed to write file: {}", e))?;
        Ok(())
    }
    
    pub fn delete_file(&self, path: &str) -> Result<(), String> {
        fs::remove_file(path)
            .map_err(|e| format!("Failed to delete file: {}", e))?;
        Ok(())
    }
    
    pub fn install_package(&self, package: &str) -> Result<(), String> {
        // Try winget first
        if Command::new("winget").arg("install").arg(package).status().is_ok() {
            return Ok(());
        }
        
        // Fallback to chocolatey
        if Command::new("choco").arg("install").arg(package).status().is_ok() {
            return Ok(());
        }
        
        // Fallback to scoop
        if Command::new("scoop").arg("install").arg(package).status().is_ok() {
            return Ok(());
        }
        
        Err(format!("Failed to install package: {}", package))
    }
}
