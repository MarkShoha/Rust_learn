//use std::{fs, path::Path};
//
//use serde::Deserialize;
//
//#[derive(Debug, Deserialize)]
//struct Config {
//    host: String,
//    port: u16,
//    debug: bool,
//}
//impl Config {
//    fn validate(&self) -> Result<(), ConfigError> {
//        if self.port == 0 {
//            return Err(ConfigError::PortErr)
//        } 
//
//        if self.host.is_empty() {
//            return Err(ConfigError::HostErr)
//        }
//        
//        Ok(())
//    }
//
//
//}
//impl Default for Config {
//    fn default() -> Self {
//        Self {
//            host: "localhost".into(),
//            port: 3380,
//            debug: false,
//        }
//    }
//}
//
//enum ConfigError {
//    Read,
//    Parse,
//    PortErr,
//    HostErr,
//}
//
//fn load_config(path: impl AsRef<Path>) -> Result<Config, ConfigError> {
//    
//    let content = fs::read_to_string(path)
//        .map_err(|_| ConfigError::Read)?;
//    
//    let config: Config = toml::from_str(&content)
//        .map_err(|_| ConfigError::Parse)?;
//    
//    config.validate()?;
//    
//    Ok(config)
//}
//
//fn main() {
//    let config = load_config("src/config.toml")
//        .unwrap_or_else(|error| {
//            match error {
//                ConfigError::Read => {
//                    eprintln!("Не удалось прочитать конфиг");
//                }
//                ConfigError::Parse => {
//                    eprintln!("Некорректный TOML");
//                }
//                ConfigError::PortErr => {
//                    eprintln!("Неверный порт");
//                }
//                ConfigError::HostErr => {
//                    eprintln!("Неверный хост");
//                }
//            }
//
//            Config::default()
//        });
//
//    println!("{config:#?}");
//}
//
//#[cfg(test)]
//mod tests {
//    use super::*;
//
//    #[test]
//    fn default_config_is_valid() {
//        let config = Config::default();
//
//        assert!(config.validate().is_ok());
//    }
//
//    #[test]
//    fn wrong_port() {
//        let mut config = Config::default();
//
//        config.port = 0;
//
//        assert!(matches!(config.validate(), Err(ConfigError::PortErr)))
//    }
//
//    #[test]
//    fn wrong_host() {
//        let mut config = Config::default();
//
//        config.host = String::new();
//
//        assert!(matches!(config.validate(), Err(ConfigError::HostErr)))
//    }
//
//    #[test]
//    fn valid_toml() {
//        let config: Config = toml::from_str(r#"
//            host = "localhost"
//            port = 8080
//            debug = true
//            "#).unwrap();
//
//        assert_eq!(config.port, 8080);
//        assert_eq!(config.host, "localhost");
//        assert!(config.debug);
//    }
//
//    #[test]
//    fn invalid_toml() {
//        let result = toml::from_str::<Config>(r#"
//            host = "localhost"
//            port = "not a number"
//            debug = true
//        "#);
//    
//        assert!(result.is_err());
//    }
//}
// 
use anyhow::{bail, Context, Result};
use uuid::Uuid;

enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

struct TaskManager {
    tasks: Vec<Task>,
}

impl TaskManager{
    
    fn new() -> Self{
        Self { tasks: Vec::new() }
    }

    fn create_task(&mut self) -> Uuid {
        let task = Task::new();
        
    }
    
}

struct Task {
    
    status: TaskStatus,
    id: Uuid,
}

impl Task {
    
    fn new() -> Self {
        let id = Uuid::now_v7();
        Self {
            status: TaskStatus::Pending,
            id,
        }
    }

    fn run(&mut self) {
        self.status = TaskStatus::Running;
    }

    fn complete(&mut self) {
        self.status = TaskStatus::Completed;
    }
    
}

fn main() {
    
}