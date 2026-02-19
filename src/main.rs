use std::io;

#[derive(Debug)]
enum Status {
    Todo,
    Done,
    Canceled,
}
#[derive(Debug)]
struct Task {
    id: usize,
    title: String,
    status: Status,
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();

    loop {
        println!("\nEnter command:");

        let mut input: String = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");

        let input = input.trim();

        if input == "exit" {
            break;
        }

        handle_command(input, &mut tasks)
    }
}

fn handle_command(cmd: &str, tasks: &mut Vec<Task>) {
    let parts: Vec<&str> = cmd.split_whitespace().collect();

    if parts.is_empty() {
        return;
    }

    match parts[0] {
        "add" => {
            if parts.len() < 2 {
                println!("Usage: add <title>");
                return;
            }
            let title = parts[1..].join(" ");
            add_task(tasks, title);
        }

        "list" => list_tasks(tasks),

        "show" => {
            if let Some(id_str) = parts.get(1) {
                match id_str.parse::<usize>() {
                    Ok(id) => show_task(tasks, id),
                    Err(_) => println!("Invalid id!"),
                }
            } else {
                println!("Usage: show <id>");
            }
        }

        "done" => update_status(tasks, parts, Status::Done),
        "todo" => update_status(tasks, parts, Status::Todo),
        "cancel" => update_status(tasks, parts, Status::Canceled),
        "delete" => delete_task(tasks, parts),
        "edit" => edit_task(tasks,parts),

        _ => println!("Unknown command!"),
    }
}

fn add_task(tasks: &mut Vec<Task>, title: String) {
    let id = tasks.len() + 1;

    let task = Task {
        id,
        title,
        status: Status::Todo,
    };

    tasks.push(task);
}

fn list_tasks(tasks: &[Task]) {
    for task in tasks {
        let status_str = match task.status {
            Status::Todo => ". Todo",
            Status::Done => "✓ Done",
            Status::Canceled => "X Canceled",
        };

        println!("[{}] {}: {}", status_str, task.id, task.title);
    }
}

fn show_task(tasks: &[Task], id: usize) {
    match tasks.iter().find(|t| t.id == id) {
        Some(task) => {
            let status_str = match task.status {
                Status::Todo => "Todo",
                Status::Done => "Done",
                Status::Canceled => "Canceled",
            };

            println!("ID: {}", task.id);
            println!("Title: {}", task.title);
            println!("Status: {}", status_str);
        }
        None => println!("Task not found!"),
    }
}

fn update_status(tasks: &mut Vec<Task>, parts: Vec<&str>, new_status: Status) {
    if let Some(id_str) = parts.get(1) {
        match id_str.parse::<usize>() {
            Ok(id) => match tasks.iter_mut().find(|t: &&mut Task| t.id == id) {
                Some(task) => {
                    task.status = new_status;
                    println!("Status update.")
                }
                None => println!("Task not found!"),
            },
            Err(_) => println!("Invalid id!"),
        }
    } else {
        println!("Usage: <command> <id>");
    }
}

fn delete_task(tasks: &mut Vec<Task>, parts: Vec<&str>) {
    if let Some(id_str) = parts.get(1) {
        match id_str.parse::<usize>() {
            Ok(id) => {
                if let Some(pos) = tasks.iter().position(|t| t.id == id) {
                    tasks.remove(pos);
                    println!("Task deleted.");
                } else {
                    println!("Task not found.")
                }
            }
            Err(_) => println!("Invalid id."),
        }
    } else {
        println!("Usage: delete <id>.")
    }
}

fn edit_task(tasks: &mut Vec<Task>, parts: Vec<&str>) {
    if parts.len() < 3 {
        println!("Usage: edit <id> <new title>");
        return;
    }

    match parts[1].parse::<usize>() {
        Ok(id) => {
            let new_title = parts[2..].join(" ");

            match tasks.iter_mut().find(|t| t.id == id) {
                Some(task) => {
                    task.title = new_title;
                    print!("Task updated.");
                }
                None => println!("Task not found."),
            }
        }
        Err(_) => println!("Invalid id.")
    }
}