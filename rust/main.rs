mod array;
mod avl;
mod hash_chaining;
mod list;
mod queue;
mod single_list;
mod stack;

use std::env;
use std::path::Path;
use std::process;

use array::Array;
use avl::AVLTree;
use hash_chaining::HashTableChaining;
use list::DoublyLinkedList;
use queue::Queue;
use single_list::SinglyLinkedList;
use stack::Stack;

struct State {
    array: Array,
    singly_list: SinglyLinkedList,
    doubly_list: DoublyLinkedList,
    queue: Queue,
    stack: Stack,
    avl: AVLTree,
    hash: HashTableChaining,
}

impl State {
    fn new() -> Self {
        Self {
            array: Array::new(100),
            singly_list: SinglyLinkedList::new(),
            doubly_list: DoublyLinkedList::new(),
            queue: Queue::new(),
            stack: Stack::new(),
            avl: AVLTree::new(),
            hash: HashTableChaining::new(100),
        }
    }

    fn reset_structure(&mut self, struct_type: char) {
        match struct_type {
            'M' => self.array = Array::new(100),
            'F' => self.singly_list = SinglyLinkedList::new(),
            'L' => self.doubly_list = DoublyLinkedList::new(),
            'Q' => self.queue = Queue::new(),
            'S' => self.stack = Stack::new(),
            'A' => self.avl.clear(),
            'H' => self.hash = HashTableChaining::new(100),
            _ => {}
        }
    }

    fn load_from_file(&mut self, struct_type: char, filename: &str, binary: bool) -> bool {
        if !Path::new(filename).exists() {
            return false;
        }
        let res = match struct_type {
            'M' => {
                if binary {
                    self.array.load_binary(filename)
                } else {
                    self.array.load_text(filename)
                }
            }
            'F' => {
                if binary {
                    self.singly_list.load_binary(filename)
                } else {
                    self.singly_list.load_text(filename)
                }
            }
            'L' => {
                if binary {
                    self.doubly_list.load_binary(filename)
                } else {
                    self.doubly_list.load_text(filename)
                }
            }
            'Q' => {
                if binary {
                    self.queue.load_binary(filename)
                } else {
                    self.queue.load_text(filename)
                }
            }
            'S' => {
                if binary {
                    self.stack.load_binary(filename)
                } else {
                    self.stack.load_text(filename)
                }
            }
            'A' => {
                if binary {
                    self.avl.load_binary(filename)
                } else {
                    self.avl.load_text(filename)
                }
            }
            'H' => {
                if binary {
                    self.hash.load_binary(filename)
                } else {
                    self.hash.load_text(filename)
                }
            }
            _ => return false,
        };
        if let Err(e) = res {
            eprintln!("Ошибка загрузки: {}", e);
            return false;
        }
        true
    }

    fn save_to_file(&self, struct_type: char, filename: &str, binary: bool) -> bool {
        let res = match struct_type {
            'M' => {
                if binary {
                    self.array.save_binary(filename)
                } else {
                    self.array.save_text(filename)
                }
            }
            'F' => {
                if binary {
                    self.singly_list.save_binary(filename)
                } else {
                    self.singly_list.save_text(filename)
                }
            }
            'L' => {
                if binary {
                    self.doubly_list.save_binary(filename)
                } else {
                    self.doubly_list.save_text(filename)
                }
            }
            'Q' => {
                if binary {
                    self.queue.save_binary(filename)
                } else {
                    self.queue.save_text(filename)
                }
            }
            'S' => {
                if binary {
                    self.stack.save_binary(filename)
                } else {
                    self.stack.save_text(filename)
                }
            }
            'A' => {
                if binary {
                    self.avl.save_binary(filename)
                } else {
                    self.avl.save_text(filename)
                }
            }
            'H' => {
                if binary {
                    self.hash.save_binary(filename)
                } else {
                    self.hash.save_text(filename)
                }
            }
            _ => return false,
        };
        if let Err(e) = res {
            eprintln!("Ошибка сохранения: {}", e);
            return false;
        }
        true
    }
}

#[derive(Default)]
struct Query {
    command: String,
    name: String,
    number: i32,
    value: String,
    value2: String,
}

fn is_binary_file(filename: &str) -> bool {
    filename.ends_with(".bin")
}

fn parse_arguments() -> Option<(String, String)> {
    let mut args = env::args();
    let _prog = args.next()?;
    let flag1 = args.next()?;
    let filename = args.next()?;
    let flag2 = args.next()?;
    let text = args.next()?;
    if args.next().is_some() {
        return None;
    }
    if flag1 != "--file" || flag2 != "--query" {
        return None;
    }
    if filename.is_empty() || text.is_empty() {
        return None;
    }
    Some((filename, text))
}

fn argument_count(command: &str) -> i32 {
    let mut chars = command.chars();
    let struct_type = match chars.next() {
        Some(c) => c,
        None => return -1,
    };
    let op: &str = chars.as_str();

    if op == "INIT" {
        return 0;
    }
    if op == "SAVE_TXT" || op == "LOAD_TXT" || op == "SAVE_BIN" || op == "LOAD_BIN" {
        return 1;
    }

    match struct_type {
        'M' => match op {
            "PUSH" | "GET" | "REMOVE" => 1,
            "SET" | "REPLACE" | "INSERT" => 2,
            "LENGTH" | "PRINT" => 0,
            _ => -1,
        },
        'F' | 'L' => match op {
            "PUSH_FRONT" | "PUSH_BACK" | "FIND" | "REMOVE" | "REMOVE_AFTER" | "REMOVE_BEFORE" => 1,
            "INSERT_AFTER" | "INSERT_BEFORE" => 2,
            "POP_FRONT" | "POP_BACK" | "PRINT" | "PRINT_F" | "PRINT_B" | "GET_FRONT" | "GET_BACK" => 0,
            _ => -1,
        },
        'Q' | 'S' => match op {
            "PUSH" => 1,
            "POP" | "PRINT" => 0,
            _ => -1,
        },
        'A' => match op {
            "INSERT" | "REMOVE" | "FIND" => 1,
            "PRINT" => 0,
            _ => -1,
        },
        'H' => match op {
            "INSERT" => 2,
            "FIND" | "REMOVE" => 1,
            "PRINT" => 0,
            _ => -1,
        },
        _ => -1,
    }
}

fn first_argument_is_number(command: &str) -> bool {
    matches!(
        command,
        "MGET" | "MSET" | "MREPLACE" | "MINSERT" | "MREMOVE" | "AINSERT" | "AREMOVE" | "AFIND"
    )
}

fn parse_query(text: &str) -> Option<Query> {
    let mut parts = text.split_whitespace();
    let command = parts.next()?.to_string();
    let name = parts.next()?.to_string();
    let count = argument_count(&command);
    if count == -1 {
        return None;
    }

    let mut q = Query {
        command,
        name,
        ..Query::default()
    };

    if count >= 1 {
        let token = parts.next()?;
        if first_argument_is_number(&q.command) {
            q.number = token.parse::<i32>().ok()?;
        } else {
            q.value = token.to_string();
        }
    }

    if count == 2 {
        let token2 = parts.next()?;
        if first_argument_is_number(&q.command) {
            q.value = token2.to_string();
        } else {
            q.value2 = token2.to_string();
        }
    }

    if parts.next().is_some() {
        return None;
    }

    Some(q)
}

fn can_create(command: &str) -> bool {
    command.contains("PUSH")
        || command.contains("INIT")
        || command.contains("INSERT")
        || command.contains("LOAD_")
}

fn execute_command(state: &mut State, struct_type: char, query: &Query) -> (bool, bool) {
    let mut changed = false;
    let cmd = query.command.as_str();
    let op = &cmd[1..];

    if op == "SAVE_TXT" {
        return (state.save_to_file(struct_type, &query.value, false), false);
    }
    if op == "SAVE_BIN" {
        return (state.save_to_file(struct_type, &query.value, true), false);
    }
    if op == "LOAD_TXT" {
        let ok = state.load_from_file(struct_type, &query.value, false);
        return (ok, ok);
    }
    if op == "LOAD_BIN" {
        let ok = state.load_from_file(struct_type, &query.value, true);
        return (ok, ok);
    }

    let ok = match struct_type {
        'M' => match cmd {
            "MINIT" => {
                state.reset_structure('M');
                changed = true;
                true
            }
            "MPUSH" => {
                if let Err(e) = state.array.push_back(query.value.as_str()) {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            "MGET" => {
                if query.number < 0 {
                    eprintln!("Error: Index out of range");
                    false
                } else {
                    match state.array.get(query.number as usize) {
                        Ok(val) => {
                            println!("-> {}", val);
                            true
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            false
                        }
                    }
                }
            }
            "MSET" | "MREPLACE" => {
                if query.number < 0 {
                    eprintln!("Error: Index out of range");
                    false
                } else if let Err(e) = state.array.replace(query.number as usize, query.value.as_str()) {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            "MLENGTH" => {
                println!("-> {}", state.array.length());
                true
            }
            "MPRINT" => {
                state.array.print();
                true
            }
            "MINSERT" => {
                if query.number < 0 {
                    eprintln!("Error: Index out of range");
                    false
                } else if let Err(e) = state.array.insert_at(query.number as usize, query.value.as_str()) {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            "MREMOVE" => {
                if query.number < 0 {
                    eprintln!("Error: Index out of range");
                    false
                } else if let Err(e) = state.array.remove_at(query.number as usize) {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            _ => false,
        },
        'F' => match cmd {
            "FINIT" => {
                state.reset_structure('F');
                changed = true;
                true
            }
            "FPUSH_FRONT" => {
                state.singly_list.push_front(query.value.as_str());
                changed = true;
                true
            }
            "FPUSH_BACK" => {
                state.singly_list.push_back(query.value.as_str());
                changed = true;
                true
            }
            "FPOP_FRONT" => {
                state.singly_list.pop_front();
                changed = true;
                true
            }
            "FPOP_BACK" => {
                state.singly_list.pop_back();
                changed = true;
                true
            }
            "FFIND" => {
                let found = state.singly_list.find_by_value(&query.value);
                println!("{}", if !found.is_null() { "-> Found" } else { "-> Not found" });
                true
            }
            "FREMOVE" => {
                changed = state.singly_list.remove_by_value(&query.value);
                true
            }
            "FINSERT_AFTER" => {
                let target = state.singly_list.find_by_value(&query.value);
                if !target.is_null() {
                    state.singly_list.insert_after(target, query.value2.as_str());
                    changed = true;
                }
                true
            }
            "FINSERT_BEFORE" => {
                let target = state.singly_list.find_by_value(&query.value);
                if !target.is_null() {
                    state.singly_list.insert_before(target, query.value2.as_str());
                    changed = true;
                }
                true
            }
            "FREMOVE_AFTER" => {
                let target = state.singly_list.find_by_value(&query.value);
                if !target.is_null() {
                    state.singly_list.remove_after(target);
                    changed = true;
                }
                true
            }
            "FREMOVE_BEFORE" => {
                let target = state.singly_list.find_by_value(&query.value);
                if !target.is_null() {
                    state.singly_list.remove_before(target);
                    changed = true;
                }
                true
            }
            "FGET_FRONT" => match state.singly_list.get_front() {
                Ok(val) => {
                    println!("-> {}", val);
                    true
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    false
                }
            },
            "FGET_BACK" => match state.singly_list.get_back() {
                Ok(val) => {
                    println!("-> {}", val);
                    true
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    false
                }
            },
            "FPRINT" => {
                state.singly_list.print();
                true
            }
            _ => false,
        },
        'L' => match cmd {
            "LINIT" => {
                state.reset_structure('L');
                changed = true;
                true
            }
            "LPUSH_FRONT" => {
                state.doubly_list.push_front(query.value.as_str());
                changed = true;
                true
            }
            "LPUSH_BACK" => {
                state.doubly_list.push_back(query.value.as_str());
                changed = true;
                true
            }
            "LPOP_FRONT" => {
                state.doubly_list.pop_front();
                changed = true;
                true
            }
            "LPOP_BACK" => {
                state.doubly_list.pop_back();
                changed = true;
                true
            }
            "LFIND" => {
                let found = state.doubly_list.find(&query.value);
                println!("{}", if !found.is_null() { "-> Found" } else { "-> Not found" });
                true
            }
            "LREMOVE" => {
                changed = state.doubly_list.remove_by_value(&query.value);
                true
            }
            "LINSERT_AFTER" => {
                let target = state.doubly_list.find(&query.value);
                if !target.is_null() {
                    state.doubly_list.insert_after(target, query.value2.as_str());
                    changed = true;
                }
                true
            }
            "LINSERT_BEFORE" => {
                let target = state.doubly_list.find(&query.value);
                if !target.is_null() {
                    state.doubly_list.insert_before(target, query.value2.as_str());
                    changed = true;
                }
                true
            }
            "LREMOVE_AFTER" => {
                let target = state.doubly_list.find(&query.value);
                if !target.is_null() {
                    state.doubly_list.remove_after(target);
                    changed = true;
                }
                true
            }
            "LREMOVE_BEFORE" => {
                let target = state.doubly_list.find(&query.value);
                if !target.is_null() {
                    state.doubly_list.remove_before(target);
                    changed = true;
                }
                true
            }
            "LGET_FRONT" => match state.doubly_list.get_front() {
                Ok(val) => {
                    println!("-> {}", val);
                    true
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    false
                }
            },
            "LGET_BACK" => match state.doubly_list.get_back() {
                Ok(val) => {
                    println!("-> {}", val);
                    true
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    false
                }
            },
            "LPRINT_F" => {
                state.doubly_list.print_forward();
                true
            }
            "LPRINT_B" => {
                state.doubly_list.print_backward();
                true
            }
            _ => false,
        },
        'Q' => match cmd {
            "QINIT" => {
                state.reset_structure('Q');
                changed = true;
                true
            }
            "QPUSH" => {
                state.queue.push(query.value.as_str());
                changed = true;
                true
            }
            "QPOP" => {
                if let Err(e) = state.queue.pop() {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            "QPRINT" => {
                state.queue.print();
                true
            }
            _ => false,
        },
        'S' => match cmd {
            "SINIT" => {
                state.reset_structure('S');
                changed = true;
                true
            }
            "SPUSH" => {
                state.stack.push(query.value.as_str());
                changed = true;
                true
            }
            "SPOP" => {
                if let Err(e) = state.stack.pop() {
                    eprintln!("Error: {}", e);
                    false
                } else {
                    changed = true;
                    true
                }
            }
            "SPRINT" => {
                state.stack.print();
                true
            }
            _ => false,
        },
        'A' => match cmd {
            "AINIT" => {
                state.reset_structure('A');
                changed = true;
                true
            }
            "AINSERT" => {
                state.avl.insert(query.number);
                changed = true;
                true
            }
            "AREMOVE" => {
                changed = state.avl.remove(query.number);
                true
            }
            "AFIND" => {
                println!(
                    "{}",
                    if state.avl.search(query.number) {
                        "-> Found"
                    } else {
                        "-> Not found"
                    }
                );
                true
            }
            "APRINT" => {
                state.avl.print();
                true
            }
            _ => false,
        },
        'H' => match cmd {
            "HINIT" => {
                state.reset_structure('H');
                changed = true;
                true
            }
            "HINSERT" => {
                state.hash.insert(query.value.as_str(), query.value2.as_str());
                changed = true;
                true
            }
            "HFIND" => {
                let res = state.hash.find(&query.value);
                if !res.is_empty() {
                    println!("-> {}", res);
                } else {
                    println!("-> Not found");
                }
                true
            }
            "HREMOVE" => {
                changed = state.hash.remove(&query.value);
                true
            }
            "HPRINT" => {
                state.hash.debug_print();
                true
            }
            _ => false,
        },
        _ => false,
    };

    (ok, changed)
}

fn main() {
    let (filename, text) = match parse_arguments() {
        Some(v) => v,
        None => {
            eprintln!("Формат: ./dbms --file <file.txt|file.bin> --query '<COMMAND> <name> [args]'");
            process::exit(1);
        }
    };

    let query = match parse_query(&text) {
        Some(q) => q,
        None => {
            eprintln!("Ошибка: Неизвестная команда или неверные аргументы.");
            process::exit(1);
        }
    };

    let struct_type = match query.command.chars().next() {
        Some(c) if "MFLQSAH".contains(c) => c,
        _ => {
            eprintln!("Ошибка: Неизвестный тип структуры.");
            process::exit(1);
        }
    };

    let mut state = State::new();
    let binary = is_binary_file(&filename);

    if Path::new(&filename).exists() {
        if !state.load_from_file(struct_type, &filename, binary) {
            eprintln!("Ошибка чтения файла данных.");
            process::exit(1);
        }
    } else if !can_create(&query.command) {
        eprintln!("Ошибка: Файл не найден, а команда не создаёт структуру.");
        process::exit(1);
    } else {
        state.reset_structure(struct_type);
    }

    let (mut success, changed) = execute_command(&mut state, struct_type, &query);
    if success && changed {
        success = state.save_to_file(struct_type, &filename, binary);
    }

    if !success {
        eprintln!("Ошибка выполнения команды или записи в файл.");
        process::exit(1);
    }
}
