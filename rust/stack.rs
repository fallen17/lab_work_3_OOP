use std::fs::File;
use std::io::{self, Read, Write};

struct Node {
    data: String,
    next: Option<Box<Node>>,
}

pub struct Stack {
    head: Option<Box<Node>>,
    count: usize,
}

impl Stack {
    pub fn new() -> Self {
        Self {
            head: None,
            count: 0,
        }
    }

    pub fn clear(&mut self) {
        while let Some(mut node) = self.head.take() {
            self.head = node.next.take();
        }
        self.count = 0;
    }

    pub fn push(&mut self, value: impl Into<String>) {
        let new_node = Box::new(Node {
            data: value.into(),
            next: self.head.take(),
        });
        self.head = Some(new_node);
        self.count += 1;
    }

    pub fn pop(&mut self) -> Result<(), &'static str> {
        match self.head.take() {
            Some(node) => {
                self.head = node.next;
                self.count -= 1;
                Ok(())
            }
            None => Err("Cannot pop from empty stack"),
        }
    }

    pub fn top(&self) -> Result<&str, &'static str> {
        match &self.head {
            Some(node) => Ok(&node.data),
            None => Err("Stack is empty"),
        }
    }

    pub fn empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn size(&self) -> usize {
        self.count
    }

    pub fn print(&self) {
        print!("Stack: [ ");
        let mut curr = &self.head;
        while let Some(node) = curr {
            print!("\"{}\" ", node.data);
            curr = &node.next;
        }
        println!("]");
    }

    pub fn save_text(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        writeln!(file, "{}", self.count)?;

        let mut curr = &self.head;
        while let Some(node) = curr {
            writeln!(file, "{}", escape_quoted(&node.data))?;
            curr = &node.next;
        }
        Ok(())
    }

    pub fn load_text(&mut self, filename: &str) -> io::Result<()> {
        let mut content = String::new();
        File::open(filename)?.read_to_string(&mut content)?;

        self.clear();
        let mut chars = content.chars().peekable();
        let total = read_usize(&mut chars)?;

        let mut temp = Stack::new();
        for _ in 0..total {
            if let Some(val) = read_quoted(&mut chars) {
                temp.push(val);
            }
        }
        while !temp.empty() {
            let val = temp.top().unwrap().to_string();
            temp.pop().unwrap();
            self.push(val);
        }
        Ok(())
    }

    pub fn save_binary(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        let total = self.count as u64;
        file.write_all(&total.to_le_bytes())?;

        let mut curr = &self.head;
        while let Some(node) = curr {
            let bytes = node.data.as_bytes();
            let len = bytes.len() as u64;
            file.write_all(&len.to_le_bytes())?;
            file.write_all(bytes)?;
            curr = &node.next;
        }
        Ok(())
    }

    pub fn load_binary(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        self.clear();

        let mut total_buf = [0u8; 8];
        file.read_exact(&mut total_buf)?;
        let total = u64::from_le_bytes(total_buf);

        let mut temp = Stack::new();
        for _ in 0..total {
            let mut len_buf = [0u8; 8];
            file.read_exact(&mut len_buf)?;
            let len = u64::from_le_bytes(len_buf) as usize;
            let mut data_buf = vec![0u8; len];
            if len > 0 {
                file.read_exact(&mut data_buf)?;
            }
            let val = String::from_utf8(data_buf)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            temp.push(val);
        }
        while !temp.empty() {
            let val = temp.top().unwrap().to_string();
            temp.pop().unwrap();
            self.push(val);
        }
        Ok(())
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for Stack {
    fn clone(&self) -> Self {
        let mut new_stack = Stack::new();
        let mut temp = Stack::new();
        let mut curr = &self.head;
        while let Some(node) = curr {
            temp.push(node.data.clone());
            curr = &node.next;
        }
        while !temp.empty() {
            let val = temp.top().unwrap().to_string();
            temp.pop().unwrap();
            new_stack.push(val);
        }
        new_stack
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        self.clear();
    }
}

fn escape_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        if ch == '\\' || ch == '"' {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

fn read_usize(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> io::Result<usize> {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
    let mut num = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            num.push(c);
            chars.next();
        } else {
            break;
        }
    }
    num.parse::<usize>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn read_quoted(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<String> {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
    if chars.peek() != Some(&'"') {
        return None;
    }
    chars.next();

    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(escaped) = chars.next() {
                out.push(escaped);
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}
