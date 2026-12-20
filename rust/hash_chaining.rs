use std::alloc::{alloc, alloc_zeroed, dealloc, Layout};
use std::fs::File;
use std::io::{self, Read, Write};
use std::ptr;

pub struct Node {
    pub key: String,
    pub value: String,
    pub next: *mut Node,
}

impl Node {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            next: ptr::null_mut(),
        }
    }
}

pub struct HashTableChaining {
    buckets: *mut *mut Node,
    capacity: usize,
}

impl HashTableChaining {
    fn alloc_buckets(cap: usize) -> *mut *mut Node {
        if cap == 0 {
            return ptr::null_mut();
        }
        let layout = Layout::array::<*mut Node>(cap).expect("Invalid layout for buckets");
        unsafe { alloc_zeroed(layout) as *mut *mut Node }
    }

    pub fn new(cap: usize) -> Self {
        Self {
            buckets: Self::alloc_buckets(cap),
            capacity: cap,
        }
    }

    fn clear_buckets(&mut self) {
        if self.buckets.is_null() {
            return;
        }
        unsafe {
            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    let temp = curr;
                    curr = (*curr).next;
                    drop(Box::from_raw(temp));
                }
            }
            let layout = Layout::array::<*mut Node>(self.capacity).unwrap();
            dealloc(self.buckets as *mut u8, layout);
        }
        self.buckets = ptr::null_mut();
        self.capacity = 0;
    }

    fn hash(&self, key: &str) -> usize {
        let bytes = key.as_bytes();
        let mut sum: u32 = 0;
        let len = bytes.len();

        let mut i = 0;
        while i < len {
            let mut part: u32 = 0;
            let mut j = 0;
            while j < 3 && (i + j) < len {
                part = part.wrapping_mul(256).wrapping_add(bytes[i + j] as u32);
                j += 1;
            }
            sum = sum.wrapping_add(part);
            i += 3;
        }

        (sum % (self.capacity as u32)) as usize
    }

    pub fn find(&self, key: &str) -> String {
        if self.capacity == 0 {
            return String::new();
        }
        let index = self.hash(key);
        unsafe {
            let mut curr = *self.buckets.add(index);
            while !curr.is_null() {
                if (*curr).key == key {
                    return (*curr).value.clone();
                }
                curr = (*curr).next;
            }
        }
        String::new()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) {
        if self.capacity == 0 {
            return;
        }
        let k = key.into();
        let v = value.into();
        let index = self.hash(&k);
        unsafe {
            let mut curr = *self.buckets.add(index);
            while !curr.is_null() {
                if (*curr).key == k {
                    (*curr).value = v;
                    return;
                }
                curr = (*curr).next;
            }
            let new_node = Box::into_raw(Box::new(Node::new(k, v)));
            (*new_node).next = *self.buckets.add(index);
            *self.buckets.add(index) = new_node;
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        if self.capacity == 0 {
            return false;
        }
        let index = self.hash(key);
        unsafe {
            let mut curr = *self.buckets.add(index);
            let mut prev: *mut Node = ptr::null_mut();
            while !curr.is_null() {
                if (*curr).key == key {
                    if prev.is_null() {
                        *self.buckets.add(index) = (*curr).next;
                    } else {
                        (*prev).next = (*curr).next;
                    }
                    drop(Box::from_raw(curr));
                    return true;
                }
                prev = curr;
                curr = (*curr).next;
            }
        }
        false
    }

    pub fn debug_print(&self) {
        println!("\n\tСостояние таблицы (метод цепочек)");
        unsafe {
            for i in 0..self.capacity {
                print!("[{}] : ", i);
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    print!("{}:{} -> ", (*curr).key, (*curr).value);
                    curr = (*curr).next;
                }
                println!("nullptr");
            }
        }
        println!("...");
    }

    pub fn save_text(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        let mut total: i32 = 0;
        unsafe {
            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    total += 1;
                    curr = (*curr).next;
                }
            }
            writeln!(file, "{} {}", self.capacity, total)?;
            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    writeln!(
                        file,
                        "{} {}",
                        escape_quoted(&(*curr).key),
                        escape_quoted(&(*curr).value)
                    )?;
                    curr = (*curr).next;
                }
            }
        }
        Ok(())
    }

    pub fn load_text(&mut self, filename: &str) -> io::Result<()> {
        let mut content = String::new();
        File::open(filename)?.read_to_string(&mut content)?;

        self.clear_buckets();
        let mut chars = content.chars().peekable();
        let new_cap = read_usize(&mut chars)?;
        let total = read_usize(&mut chars)?;

        self.buckets = Self::alloc_buckets(new_cap);
        self.capacity = new_cap;

        for _ in 0..total {
            if let (Some(k), Some(v)) = (read_quoted(&mut chars), read_quoted(&mut chars)) {
                self.insert(k, v);
            }
        }
        Ok(())
    }

    pub fn save_binary(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        let mut total: u64 = 0;
        unsafe {
            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    total += 1;
                    curr = (*curr).next;
                }
            }
            let cap = self.capacity as i32;
            file.write_all(&cap.to_le_bytes())?;
            file.write_all(&total.to_le_bytes())?;

            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    let kbytes = (*curr).key.as_bytes();
                    let vbytes = (*curr).value.as_bytes();
                    file.write_all(&(kbytes.len() as u64).to_le_bytes())?;
                    file.write_all(kbytes)?;
                    file.write_all(&(vbytes.len() as u64).to_le_bytes())?;
                    file.write_all(vbytes)?;
                    curr = (*curr).next;
                }
            }
        }
        Ok(())
    }

    pub fn load_binary(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        self.clear_buckets();

        let mut cap_buf = [0u8; 4];
        let mut total_buf = [0u8; 8];
        file.read_exact(&mut cap_buf)?;
        file.read_exact(&mut total_buf)?;

        let new_cap = i32::from_le_bytes(cap_buf) as usize;
        let total = u64::from_le_bytes(total_buf);

        self.buckets = Self::alloc_buckets(new_cap);
        self.capacity = new_cap;

        for _ in 0..total {
            let k = read_bin_string(&mut file)?;
            let v = read_bin_string(&mut file)?;
            self.insert(k, v);
        }
        Ok(())
    }
}

impl Drop for HashTableChaining {
    fn drop(&mut self) {
        self.clear_buckets();
    }
}

fn read_bin_string(file: &mut File) -> io::Result<String> {
    let mut len_buf = [0u8; 8];
    file.read_exact(&mut len_buf)?;
    let len = u64::from_le_bytes(len_buf) as usize;
    if len == 0 {
        return Ok(String::new());
    }
    let layout = Layout::array::<u8>(len).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    unsafe {
        let ptr = alloc(layout);
        if ptr.is_null() {
            return Err(io::Error::new(io::ErrorKind::OutOfMemory, "Allocation failed"));
        }
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        let read_res = file.read_exact(slice);
        let res = read_res.and_then(|_| {
            std::str::from_utf8(slice)
                .map(|s| s.to_owned())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        });
        dealloc(ptr, layout);
        res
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
