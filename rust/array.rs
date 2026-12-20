use std::alloc::{alloc, dealloc, Layout};
use std::fs::File;
use std::io::{self, Read, Write};
use std::ptr;

pub struct Array {
    data: *mut String,
    size: usize,
    capacity: usize,
}

impl Array {
    fn alloc_strings(cap: usize) -> *mut String {
        if cap == 0 {
            return ptr::null_mut();
        }
        let layout = Layout::array::<String>(cap).expect("Invalid layout for Array");
        unsafe {
            let ptr = alloc(layout) as *mut String;
            if ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            for i in 0..cap {
                ptr::write(ptr.add(i), String::new());
            }
            ptr
        }
    }

    pub fn new(fixed_capacity: usize) -> Self {
        Self {
            data: Self::alloc_strings(fixed_capacity),
            size: 0,
            capacity: fixed_capacity,
        }
    }

    fn deallocate(&mut self) {
        if !self.data.is_null() {
            unsafe {
                for i in 0..self.capacity {
                    ptr::drop_in_place(self.data.add(i));
                }
                let layout = Layout::array::<String>(self.capacity).unwrap();
                dealloc(self.data as *mut u8, layout);
            }
            self.data = ptr::null_mut();
        }
        self.size = 0;
        self.capacity = 0;
    }

    pub fn push_back(&mut self, value: impl Into<String>) -> Result<(), &'static str> {
        if self.size >= self.capacity {
            return Err("Array overflow: cannot add to full array");
        }
        unsafe {
            *self.data.add(self.size) = value.into();
        }
        self.size += 1;
        Ok(())
    }

    pub fn get(&self, index: usize) -> Result<&str, &'static str> {
        if index >= self.size {
            return Err("Index out of range");
        }
        unsafe { Ok(&*self.data.add(index)) }
    }

    pub fn insert_at(&mut self, index: usize, value: impl Into<String>) -> Result<(), &'static str> {
        if index > self.size {
            return Err("Index out of range");
        }
        if self.size >= self.capacity {
            return Err("Array overflow: cannot insert into full array");
        }
        unsafe {
            for i in (index + 1..=self.size).rev() {
                let prev = (*self.data.add(i - 1)).clone();
                *self.data.add(i) = prev;
            }
            *self.data.add(index) = value.into();
        }
        self.size += 1;
        Ok(())
    }

    pub fn remove_at(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.size {
            return Err("Index out of range");
        }
        unsafe {
            for i in index..self.size - 1 {
                let next = (*self.data.add(i + 1)).clone();
                *self.data.add(i) = next;
            }
            (*self.data.add(self.size - 1)).clear();
        }
        self.size -= 1;
        Ok(())
    }

    pub fn replace(&mut self, index: usize, value: impl Into<String>) -> Result<(), &'static str> {
        if index >= self.size {
            return Err("Index out of range");
        }
        unsafe {
            *self.data.add(index) = value.into();
        }
        Ok(())
    }

    pub fn length(&self) -> usize {
        self.size
    }

    pub fn max_capacity(&self) -> usize {
        self.capacity
    }

    pub fn empty(&self) -> bool {
        self.size == 0
    }

    pub fn print(&self) {
        print!("[");
        unsafe {
            for i in 0..self.size {
                print!(
                    "\"{}\"{}",
                    *self.data.add(i),
                    if i + 1 < self.size { ", " } else { " " }
                );
            }
        }
        println!("] (size: {}, max_capacity: {})", self.size, self.capacity);
    }

    pub fn save_text(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        writeln!(file, "{} {}", self.capacity, self.size)?;
        unsafe {
            for i in 0..self.size {
                writeln!(file, "{}", escape_quoted(&*self.data.add(i)))?;
            }
        }
        Ok(())
    }

    pub fn load_text(&mut self, filename: &str) -> io::Result<()> {
        let mut content = String::new();
        File::open(filename)?.read_to_string(&mut content)?;

        let mut chars = content.chars().peekable();
        let new_cap = read_usize(&mut chars)?;
        let new_size = read_usize(&mut chars)?;

        self.deallocate();
        *self = Array::new(new_cap);

        for _ in 0..new_size {
            if let Some(val) = read_quoted(&mut chars) {
                let _ = self.push_back(val);
            }
        }
        Ok(())
    }

    pub fn save_binary(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        file.write_all(&(self.capacity as u64).to_le_bytes())?;
        file.write_all(&(self.size as u64).to_le_bytes())?;

        unsafe {
            for i in 0..self.size {
                let bytes = (*self.data.add(i)).as_bytes();
                file.write_all(&(bytes.len() as u64).to_le_bytes())?;
                file.write_all(bytes)?;
            }
        }
        Ok(())
    }

    pub fn load_binary(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        let mut buf64 = [0u8; 8];
        file.read_exact(&mut buf64)?;
        let new_cap = u64::from_le_bytes(buf64) as usize;
        file.read_exact(&mut buf64)?;
        let new_size = u64::from_le_bytes(buf64);

        self.deallocate();
        *self = Array::new(new_cap);

        for _ in 0..new_size {
            let val = read_bin_string(&mut file)?;
            let _ = self.push_back(val);
        }
        Ok(())
    }
}

impl Clone for Array {
    fn clone(&self) -> Self {
        let mut copy = Array::new(self.capacity);
        unsafe {
            for i in 0..self.size {
                let _ = copy.push_back((*self.data.add(i)).clone());
            }
        }
        copy
    }
}

impl Drop for Array {
    fn drop(&mut self) {
        self.deallocate();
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
