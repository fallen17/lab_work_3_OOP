use std::fs::File;
use std::io::{self, Read, Write};
use std::ptr;

struct Node {
    value: i32,
    height: i32,
    left: *mut Node,
    right: *mut Node,
}

impl Node {
    fn new(value: i32) -> Self {
        Self {
            value,
            height: 1,
            left: ptr::null_mut(),
            right: ptr::null_mut(),
        }
    }
}

pub struct AVLTree {
    root: *mut Node,
    count: usize,
}

impl AVLTree {
    pub fn new() -> Self {
        Self {
            root: ptr::null_mut(),
            count: 0,
        }
    }

    fn get_height(node: *mut Node) -> i32 {
        if node.is_null() {
            0
        } else {
            unsafe { (*node).height }
        }
    }

    fn get_balance(node: *mut Node) -> i32 {
        if node.is_null() {
            0
        } else {
            unsafe { Self::get_height((*node).left) - Self::get_height((*node).right) }
        }
    }

    fn update_height(node: *mut Node) {
        if !node.is_null() {
            unsafe {
                let lh = Self::get_height((*node).left);
                let rh = Self::get_height((*node).right);
                (*node).height = 1 + lh.max(rh);
            }
        }
    }

    fn find_min(mut node: *mut Node) -> *mut Node {
        unsafe {
            while !node.is_null() && !(*node).left.is_null() {
                node = (*node).left;
            }
        }
        node
    }

    fn rotate_left(x: *mut Node) -> *mut Node {
        unsafe {
            let y = (*x).right;
            let t2 = (*y).left;

            (*y).left = x;
            (*x).right = t2;

            Self::update_height(x);
            Self::update_height(y);
            y
        }
    }

    fn rotate_right(y: *mut Node) -> *mut Node {
        unsafe {
            let x = (*y).left;
            let t2 = (*x).right;

            (*x).right = y;
            (*y).left = t2;

            Self::update_height(y);
            Self::update_height(x);
            x
        }
    }

    fn balance(node: *mut Node) -> *mut Node {
        if node.is_null() {
            return node;
        }
        Self::update_height(node);
        let bf = Self::get_balance(node);

        unsafe {
            if bf > 1 && Self::get_balance((*node).left) >= 0 {
                return Self::rotate_right(node);
            }
            if bf < -1 && Self::get_balance((*node).right) <= 0 {
                return Self::rotate_left(node);
            }
            if bf > 1 && Self::get_balance((*node).left) < 0 {
                (*node).left = Self::rotate_left((*node).left);
                return Self::rotate_right(node);
            }
            if bf < -1 && Self::get_balance((*node).right) > 0 {
                (*node).right = Self::rotate_right((*node).right);
                return Self::rotate_left(node);
            }
        }
        node
    }

    fn insert_node(node: *mut Node, value: i32, inserted: &mut bool) -> *mut Node {
        if node.is_null() {
            *inserted = true;
            return Box::into_raw(Box::new(Node::new(value)));
        }
        unsafe {
            if value < (*node).value {
                (*node).left = Self::insert_node((*node).left, value, inserted);
            } else if value > (*node).value {
                (*node).right = Self::insert_node((*node).right, value, inserted);
            } else {
                return node;
            }
        }
        Self::balance(node)
    }

    fn search_node(node: *mut Node, value: i32) -> *mut Node {
        if node.is_null() {
            return ptr::null_mut();
        }
        unsafe {
            if (*node).value == value {
                return node;
            }
            if value < (*node).value {
                Self::search_node((*node).left, value)
            } else {
                Self::search_node((*node).right, value)
            }
        }
    }

    fn remove_node(mut node: *mut Node, value: i32, removed: &mut bool) -> *mut Node {
        if node.is_null() {
            return ptr::null_mut();
        }
        unsafe {
            if value < (*node).value {
                (*node).left = Self::remove_node((*node).left, value, removed);
            } else if value > (*node).value {
                (*node).right = Self::remove_node((*node).right, value, removed);
            } else {
                *removed = true;
                if (*node).left.is_null() || (*node).right.is_null() {
                    let temp = if !(*node).left.is_null() {
                        (*node).left
                    } else {
                        (*node).right
                    };
                    if temp.is_null() {
                        drop(Box::from_raw(node));
                        node = ptr::null_mut();
                    } else {
                        (*node).value = (*temp).value;
                        (*node).height = (*temp).height;
                        (*node).left = (*temp).left;
                        (*node).right = (*temp).right;
                        drop(Box::from_raw(temp));
                    }
                } else {
                    let temp = Self::find_min((*node).right);
                    (*node).value = (*temp).value;
                    let mut dummy = false;
                    (*node).right = Self::remove_node((*node).right, (*temp).value, &mut dummy);
                }
            }
        }
        if node.is_null() {
            return ptr::null_mut();
        }
        Self::balance(node)
    }

    fn clear_node(node: *mut Node) {
        if node.is_null() {
            return;
        }
        unsafe {
            Self::clear_node((*node).left);
            Self::clear_node((*node).right);
            drop(Box::from_raw(node));
        }
    }

    fn copy_tree(node: *mut Node) -> *mut Node {
        if node.is_null() {
            return ptr::null_mut();
        }
        unsafe {
            let new_node = Box::into_raw(Box::new(Node::new((*node).value)));
            (*new_node).height = (*node).height;
            (*new_node).left = Self::copy_tree((*node).left);
            (*new_node).right = Self::copy_tree((*node).right);
            new_node
        }
    }

    fn print_node(node: *mut Node, prefix: &str, is_left: bool) {
        if node.is_null() {
            return;
        }
        unsafe {
            println!(
                "{}{}{} (h:{})",
                prefix,
                if is_left { "├── " } else { "└── " },
                (*node).value,
                (*node).height
            );
            let next_prefix = format!("{}{}", prefix, if is_left { "│   " } else { "    " });
            Self::print_node((*node).left, &next_prefix, true);
            Self::print_node((*node).right, &next_prefix, false);
        }
    }

    pub fn insert(&mut self, value: i32) {
        let mut inserted = false;
        self.root = Self::insert_node(self.root, value, &mut inserted);
        if inserted {
            self.count += 1;
        }
    }

    pub fn search(&self, value: i32) -> bool {
        !Self::search_node(self.root, value).is_null()
    }

    pub fn remove(&mut self, value: i32) -> bool {
        let mut removed = false;
        self.root = Self::remove_node(self.root, value, &mut removed);
        if removed {
            self.count -= 1;
        }
        removed
    }

    pub fn min(&self) -> Result<i32, &'static str> {
        if self.root.is_null() {
            Err("AVL tree is empty")
        } else {
            unsafe { Ok((*Self::find_min(self.root)).value) }
        }
    }

    pub fn height(&self) -> i32 {
        Self::get_height(self.root)
    }

    pub fn empty(&self) -> bool {
        self.root.is_null()
    }

    pub fn size(&self) -> usize {
        self.count
    }

    pub fn clear(&mut self) {
        Self::clear_node(self.root);
        self.root = ptr::null_mut();
        self.count = 0;
    }

    pub fn print(&self) {
        Self::print_node(self.root, "", true);
    }

    fn save_text_node(node: *mut Node, file: &mut File) -> io::Result<()> {
        if node.is_null() {
            return Ok(());
        }
        unsafe {
            write!(file, "{} ", (*node).value)?;
            Self::save_text_node((*node).left, file)?;
            Self::save_text_node((*node).right, file)?;
        }
        Ok(())
    }

    pub fn save_text(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        writeln!(file, "{}", self.count)?;
        Self::save_text_node(self.root, &mut file)?;
        writeln!(file)?;
        Ok(())
    }

    pub fn load_text(&mut self, filename: &str) -> io::Result<()> {
        let mut content = String::new();
        File::open(filename)?.read_to_string(&mut content)?;

        self.clear();
        let mut iter = content.split_whitespace();
        let total = iter
            .next()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing element count"))?
            .parse::<usize>()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        for _ in 0..total {
            if let Some(tok) = iter.next() {
                let val = tok
                    .parse::<i32>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                self.insert(val);
            }
        }
        Ok(())
    }

    fn save_binary_node(node: *mut Node, file: &mut File) -> io::Result<()> {
        if node.is_null() {
            return Ok(());
        }
        unsafe {
            file.write_all(&(*node).value.to_le_bytes())?;
            Self::save_binary_node((*node).left, file)?;
            Self::save_binary_node((*node).right, file)?;
        }
        Ok(())
    }

    pub fn save_binary(&self, filename: &str) -> io::Result<()> {
        let mut file = File::create(filename)?;
        file.write_all(&(self.count as u64).to_le_bytes())?;
        Self::save_binary_node(self.root, &mut file)?;
        Ok(())
    }

    pub fn load_binary(&mut self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;
        self.clear();

        let mut total_buf = [0u8; 8];
        file.read_exact(&mut total_buf)?;
        let total = u64::from_le_bytes(total_buf);

        let mut val_buf = [0u8; 4];
        for _ in 0..total {
            file.read_exact(&mut val_buf)?;
            let val = i32::from_le_bytes(val_buf);
            self.insert(val);
        }
        Ok(())
    }
}

impl Default for AVLTree {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for AVLTree {
    fn clone(&self) -> Self {
        Self {
            root: Self::copy_tree(self.root),
            count: self.count,
        }
    }
}

impl Drop for AVLTree {
    fn drop(&mut self) {
        self.clear();
    }
}
