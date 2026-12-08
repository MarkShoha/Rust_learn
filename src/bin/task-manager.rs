
use std::collections::HashMap;
use anyhow::{Result, bail};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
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
            bail!(format!("Не найдена задача для удаления с id: {}", id));
        }
        
        Ok(())
    }

    fn find_task(&self, id: &str) -> Result<&Task, anyhow::Error> {
        if let Some(founded_task) = self.tasks.get(id) {
            Ok(founded_task)
        } else {
            bail!(format!("Не найдена задача с id: {}", id))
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
            bail!(format!("Не найдена задача для запуска с id: {}", id));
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
            bail!(format!("Не найдена задача с id: {}", id));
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
            bail!(format!("Не найдена задача с id: {}\n Починка не удалась.", id));
        }
        
        Ok(())
    }

    fn filter_by_status(&self, status: TaskStatus) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| task.status == status)
            .collect()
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
    println!("{}", id);
    let id2 = manager.create_task();

    println!("{:?}", manager.filter_by_status(TaskStatus::Pending));
    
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
    fn wrong_repair() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();
        manager.start(&id).unwrap();
        assert!(manager.repair(&id, TaskStatus::Completed).is_err());
    }
    

    #[test]
    fn repair_check() {
        let mut manager = TaskManager::new();
        let id = manager.create_task();

        manager.start(&id).unwrap();
        let _ = manager.start(&id);
        assert!(!manager.repair(&id, TaskStatus::Pending).is_err());
        
    }
}