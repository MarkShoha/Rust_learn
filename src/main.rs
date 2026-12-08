use std::collections::HashMap;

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
use anyhow::{Context, Result, bail};
use uuid::Uuid;

#[derive(Debug, PartialEq, PartialOrd)]
enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

struct TaskManager {
    tasks: HashMap<String, Task>,
}

impl TaskManager {
    fn new() -> Self {
        Self {
            tasks: HashMap::new(),
        }
    }

    fn create_task(&mut self) -> String {
        let task = Task::new();
        let task_id = task.id.clone();

        self.tasks.insert(task.id.clone(), task);

        task_id
    }

    fn delete(&mut self, id: &str) -> Result<(), anyhow::Error> {
        if let Some(founded_task) = self.tasks.get_mut(id) {
            if founded_task.status == TaskStatus::Completed {
                self.tasks.remove(id);
            } else {
                bail!(format!(
                    "Ваша задача имеет статус {:?}\n Для удаления она должна иметь статус Completed. Завершите задачу, а затем удаляйте.",
                    founded_task.status
                ));
            }
        } else {
            bail!(format!("Не найдена задача для удаления с id: {}", &id));
        }
        
        Ok(())
    }

    fn find_task(&self, id: &str) -> Result<&Task, anyhow::Error> {
        if let Some(founded_task) = self.tasks.get(id) {
            Ok(founded_task)
        } else {
            bail!(format!("Не найдена задача с id: {}", &id))
        }
    }

    fn start(&mut self, id: &str) -> Result<(), anyhow::Error> {
        if let Some(founded_task) = self.tasks.get_mut(id) {
            if founded_task.status == TaskStatus::Pending {
                founded_task.run();
            } else {
                founded_task.status = TaskStatus::Failed;
                
                bail!(format!(
                    "Ваша задача имеет статус {:?}\n Ей будет назначен статус failed. Для старта задачи она должна быть Pending. Для восстановления задачи вызовите метод repair(id, status)",
                    founded_task.status
                ));
            }
        } else {
            bail!(format!("Не найдена задача для запуска с id: {}", &id));
        }

        Ok(())
    }

    fn complete(&mut self, id: &str) -> Result<(), anyhow::Error> {
        if let Some(founded_task) = self.tasks.get_mut(id) {
            if founded_task.status == TaskStatus::Running {
                founded_task.complete();
            } else {
                founded_task.status = TaskStatus::Failed;
                
                bail!(format!(
                    "Ваша задача имеет статус {:?}\n Ей будет назначен статус failed. Для завершения задачи нужно ее запустить. Для восстановления задачи вызовите метод repair(id, status)",
                    founded_task.status
                ));
            }
        } else {
            bail!(format!("Не найдена задача с id: {}", &id));
        }

        Ok(())
    }

    fn repair(&mut self, id: &str, target_status: TaskStatus) -> Result<(), anyhow::Error> {
        if let Some(founded_task) = self.tasks.get_mut(id) {
            if founded_task.status == TaskStatus::Failed {
                founded_task.status = target_status;
            } else {
                bail!(format!(
                    "Ваша задача имеет статус {:?}\n Для починки необходим статус Failed. Починка не удалась.",
                    founded_task.status
                ));
            }
        } else {
            bail!(format!("Не найдена задача с id: {}\n Починка не удалась.", &id));
        }
        
        Ok(())
    }
}

#[derive(Debug)]
struct Task {
    status: TaskStatus,
    id: String,
}

impl Task {
    fn new() -> Self {
        let id = Uuid::new_v4().to_string();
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

fn main() -> Result<(), anyhow::Error> {
    let mut manager = TaskManager::new();
    let id = manager.create_task();
    println!("{}", &id);
    manager.start(&id)?;
    println!("{:?}", manager.find_task(&id)?);
    manager.complete(&id)?;
    println!("{:?}", manager.find_task(&id)?);

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_task_id() {
        let manager = TaskManager::new();
        let id = "some_wrog_Uuid";
        assert!(manager.find_task(id).is_err()); 
    }

    #[test]
    fn wrong_run_to_started() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();
        manager.start(&id).unwrap();
        assert!(manager.start(&id).is_err());
    }

    #[test]
    fn wrong_run_to_completed() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();
        manager.start(&id).unwrap();
        manager.complete(&id).unwrap();
        assert!(manager.start(&id).is_err());
    }

    #[test]
    fn wrong_run_to_failed() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();
        manager.start(&id).unwrap();
        assert!(manager.start(&id).is_err());
    }

    #[test]
    fn repair_check() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();

        manager.start(&id).unwrap();
        manager.start(&id).unwrap_or_else();
        
    }
}