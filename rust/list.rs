use std::fs::File;
use std::io::{self, Read, Write};
use std::ptr;

pub struct Node {
    pub data: String,
    pub next: *mut Node,
    pub prev: *mut Node,
}

pub struct DoublyLinkedList {
    head: *mut Node,
    tail: *mut Node,
    count: usize,
}

impl DoublyLinkedList {
    pub fn new() -> Self {
        Self {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
            count: 0,
        }
    }

    pub fn clear(&mut self) {
        while !self.head.is_null() {
            unsafe {
                let temp = self.head;
                self.head = (*temp).next;
                drop(Box::from_raw(temp));
            }
        }
        self.tail = ptr::null_mut();
        self.count = 0;
    }

    pub fn push_front(&mut self, value: impl Into<String>) {
        let new_node = Box::into_raw(Box::new(Node {
            data: value.into(),
            next: self.head,
            prev: ptr::null_mut(),
        }));
        if !self.head.is_null() {
            unsafe {
                (*self.head).prev = new_node;
            }
        } else {
            self.tail = new_node;
        }
        self.head = new_node;
        self.count += 1;
    }

    pub fn push_back(&mut self, value: impl Into<String>) {
        let new_node = Box::into_raw(Box::new(Node {
            data: value.into(),
            next: ptr::null_mut(),
            prev: self.tail,
        }));
        if !self.tail.is_null() {
            unsafe {
                (*self.tail).next = new_node;
            }
        } else {
            self.head = new_node;
        }
        self.tail = new_node;
        self.count += 1;
    }

    pub fn insert_after(&mut self, target: *mut Node, value: impl Into<String>) {
        if target.is_null() {
            return;
        }
        if target == self.tail {
            self.push_back(value);
            return;
        }
        unsafe {
            let new_node = Box::into_raw(Box::new(Node {
                data: value.into(),
                next: (*target).next,
                prev: target,
            }));
            (*(*target).next).prev = new_node;
            (*target).next = new_node;
        }
        self.count += 1;
    }

    pub fn insert_before(&mut self, target: *mut Node, value: impl Into<String>) {
        if target.is_null() {
            return;
        }
        if target == self.head {
            self.push_front(value);
            return;
        }
        unsafe {
            let new_node = Box::into_raw(Box::new(Node {
                data: value.into(),
                next: target,
                prev: (*target).prev,
            }));
            (*(*target).prev).next = new_node;
            (*target).prev = new_node;
        }
        self.count += 1;
    }

    pub fn pop_front(&mut self) {
        if self.head.is_null() {
            return;
        }
        unsafe {
            let temp = self.head;
            self.head = (*temp).next;
            if !self.head.is_null() {
                (*self.head).prev = ptr::null_mut();
            } else {
                self.tail = ptr::null_mut();
            }
            drop(Box::from_raw(temp));
        }
        self.count -= 1;
    }

    pub fn pop_back(&mut self) {
        if self.tail.is_null() {
            return;
        }
        unsafe {
            let temp = self.tail;
            self.tail = (*temp).prev;
            if !self.tail.is_null() {
                (*self.tail).next = ptr::null_mut();
            } else {
                self.head = ptr::null_mut();
            }
            drop(Box::from_raw(temp));
        }
        self.count -= 1;
    }

    pub fn remove_after(&mut self, target: *mut Node) {
        if target.is_null() {
            return;
        }
        unsafe {
            if (*target).next.is_null() {
                return;
            }
            let temp = (*target).next;
            (*target).next = (*temp).next;
            if !(*temp).next.is_null() {
                (*(*temp).next).prev = target;
            } else {
                self.tail = target;
            }
            drop(Box::from_raw(temp));
        }
        self.count -= 1;
    }

    pub fn remove_before(&mut self, target: *mut Node) {
        if target.is_null() {
            return;
        }
        unsafe {
            if (*target).prev.is_null() {
                return;
            }
            let temp = (*target).prev;
            (*target).prev = (*temp).prev;
            if !(*temp).prev.is_null() {
                (*(*temp).prev).next = target;
            } else {
                self.head = target;
            }
            drop(Box::from_raw(temp));
        }
        self.count -= 1;
    }

    pub fn find(&self, value: &str) -> *mut Node {
        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                if (*curr).data == value {
                    return curr;
                }
                curr = (*curr).next;
            }
        }
        ptr::null_mut()
    }

    pub fn remove_by_value(&mut self, value: &str) -> bool {
        let target = self.find(value);
        if target.is_null() {
            return false;
        }
        if target == self.head {
            self.pop_front();
        } else if target == self.tail {
            self.pop_back();
        } else {
            unsafe {
                (*(*target).prev).next = (*target).next;
                (*(*target).next).prev = (*target).prev;
                drop(Box::from_raw(target));
            }
            self.count -= 1;
        }
        true
    }

    pub fn get_front(&self) -> Result<&str, &'static str> {
        if self.head.is_null() {
            Err("List is empty")
        } else {
            unsafe { Ok(&(*self.head).data) }
        }
    }

    pub fn get_back(&self) -> Result<&str, &'static str> {
        if self.tail.is_null() {
            Err("List is empty")
        } else {
            unsafe { Ok(&(*self.tail).data) }
        }
    }

    pub fn empty(&self) -> bool {
        self.head.is_null()
    }

    pub fn size(&self) -> usize {
        self.count
    }

    pub fn print_forward(&self) {
        print!("List (forward): [ ");
        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                print!("\"{}\" ", (*curr).data);
                curr = (*curr).next;
            }
        }
        println!("]");
    }

    pub fn print_backward(&self) {
        print!("List (backward): [ ");
        let mut curr = self.tail;
        unsafe {
            while !curr.is_null() {
                print!("\"{}\" ", (*curr).data);
                curr = (*curr).prev;
            }
        }
        println!("]");
    }

    pub fn save_text(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        writeln!(file, "{}", self.count)?;
        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                writeln!(file, "{}", escape_quoted(&(*curr).data))?;
                curr = (*curr).next;
            }
        }
        Ok(())
    }

    pub fn load_text(&mut self, filename: &str) -> io::Result<()> {
        let mut content = String::new();
        File::open(filename)?.read_to_string(&mut content)?;

        self.clear();
        let mut chars = content.chars().peekable();
        let total = read_usize(&mut chars)?;
        for _ in 0..total {
            if let Some(val) = read_quoted(&mut chars) {
                self.push_back(val);
            }
        }
        Ok(())
    }

    pub fn save_binary(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        let total = self.count as u64;
        file.write_all(&total.to_le_bytes())?;

        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                let bytes = (*curr).data.as_bytes();
                let len = bytes.len() as u64;
                file.write_all(&len.to_le_bytes())?;
                file.write_all(bytes)?;
                curr = (*curr).next;
            }
        }
        Ok(())
    }

    pub fn load_binary(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        self.clear();

        let mut total_buf = [0u8; 8];
        file.read_exact(&mut total_buf)?;
        let total = u64::from_le_bytes(total_buf);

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
            self.push_back(val);
        }
        Ok(())
    }
}

impl Default for DoublyLinkedList {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for DoublyLinkedList {
    fn clone(&self) -> Self {
        let mut new_list = DoublyLinkedList::new();
        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                new_list.push_back((*curr).data.clone());
                curr = (*curr).next;
            }
        }
        new_list
    }
}

impl Drop for DoublyLinkedList {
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
