mod array;
mod avl;
mod hash_chaining;
mod list;
mod queue;
mod single_list;
mod stack;

use std::fs;

fn cleanup(path: &str) {
    let _ = fs::remove_file(path);
}

#[cfg(test)]
mod stack_tests {
    use super::cleanup;
    use super::stack::Stack;

    #[test]
    fn push_pop_top_and_empty() {
        let mut s = Stack::new();
        assert!(s.empty());
        assert_eq!(s.size(), 0);
        assert!(s.top().is_err());
        assert!(s.pop().is_err());

        s.push("a");
        s.push("b");
        s.push("c");
        assert!(!s.empty());
        assert_eq!(s.size(), 3);
        assert_eq!(s.top().unwrap(), "c");

        s.pop().unwrap();
        assert_eq!(s.top().unwrap(), "b");
        assert_eq!(s.size(), 2);

        s.clear();
        assert!(s.empty());
        assert_eq!(s.size(), 0);
    }

    #[test]
    fn clone_preserves_order() {
        let mut s = Stack::new();
        s.push("1");
        s.push("2");
        s.push("3");

        let mut c = s.clone();
        assert_eq!(c.size(), 3);
        assert_eq!(c.top().unwrap(), "3");
        c.pop().unwrap();
        assert_eq!(c.top().unwrap(), "2");
        assert_eq!(s.top().unwrap(), "3");
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut s = Stack::new();
        s.push("hello world");
        s.push("quote \"here\"");
        s.push("slash \\ path");

        let txt = "test_stack.txt";
        let bin = "test_stack.bin";

        s.save_text(txt).unwrap();
        let mut s_txt = Stack::new();
        s_txt.load_text(txt).unwrap();
        assert_eq!(s_txt.size(), 3);
        assert_eq!(s_txt.top().unwrap(), "slash \\ path");
        s_txt.pop().unwrap();
        assert_eq!(s_txt.top().unwrap(), "quote \"here\"");
        s_txt.pop().unwrap();
        assert_eq!(s_txt.top().unwrap(), "hello world");

        s.save_binary(bin).unwrap();
        let mut s_bin = Stack::new();
        s_bin.load_binary(bin).unwrap();
        assert_eq!(s_bin.size(), 3);
        assert_eq!(s_bin.top().unwrap(), "slash \\ path");
        s_bin.pop().unwrap();
        assert_eq!(s_bin.top().unwrap(), "quote \"here\"");
        s_bin.pop().unwrap();
        assert_eq!(s_bin.top().unwrap(), "hello world");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod queue_tests {
    use super::cleanup;
    use super::queue::Queue;

    #[test]
    fn push_pop_front_back() {
        let mut q = Queue::new();
        assert!(q.empty());
        assert!(q.front().is_err());
        assert!(q.back().is_err());
        assert!(q.pop().is_err());

        q.push("first");
        q.push("second");
        q.push("third");
        assert_eq!(q.size(), 3);
        assert_eq!(q.front().unwrap(), "first");
        assert_eq!(q.back().unwrap(), "third");

        q.pop().unwrap();
        assert_eq!(q.front().unwrap(), "second");
        q.pop().unwrap();
        assert_eq!(q.front().unwrap(), "third");
        assert_eq!(q.back().unwrap(), "third");
        q.pop().unwrap();
        assert!(q.empty());
    }

    #[test]
    fn clone_independence() {
        let mut q = Queue::new();
        q.push("x");
        q.push("y");
        let mut c = q.clone();
        c.pop().unwrap();
        assert_eq!(q.size(), 2);
        assert_eq!(c.size(), 1);
        assert_eq!(q.front().unwrap(), "x");
        assert_eq!(c.front().unwrap(), "y");
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut q = Queue::new();
        q.push("alpha");
        q.push("beta \"2\"");
        q.push("gamma\\3");

        let txt = "test_queue.txt";
        let bin = "test_queue.bin";

        q.save_text(txt).unwrap();
        let mut q_txt = Queue::new();
        q_txt.load_text(txt).unwrap();
        assert_eq!(q_txt.size(), 3);
        assert_eq!(q_txt.front().unwrap(), "alpha");
        assert_eq!(q_txt.back().unwrap(), "gamma\\3");

        q.save_binary(bin).unwrap();
        let mut q_bin = Queue::new();
        q_bin.load_binary(bin).unwrap();
        assert_eq!(q_bin.size(), 3);
        assert_eq!(q_bin.front().unwrap(), "alpha");
        assert_eq!(q_bin.back().unwrap(), "gamma\\3");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod single_list_tests {
    use super::cleanup;
    use super::single_list::SinglyLinkedList;

    #[test]
    fn push_pop_find_remove() {
        let mut list = SinglyLinkedList::new();
        assert!(list.empty());
        assert!(list.get_front().is_err());
        assert!(list.get_back().is_err());

        list.push_back("b");
        list.push_front("a");
        list.push_back("d");
        let node_b = list.find_by_value("b");
        assert!(!node_b.is_null());
        list.insert_after(node_b, "c");
        list.insert_before(node_b, "ab");
        assert_eq!(list.size(), 5);

        assert!(list.remove_by_value("ab"));
        assert!(!list.remove_by_value("missing"));
        assert_eq!(list.size(), 4);

        let node_c = list.find_by_value("c");
        list.remove_before(node_c);
        list.remove_after(node_c);
        assert_eq!(list.size(), 2);
        assert_eq!(list.get_front().unwrap(), "a");
        assert_eq!(list.get_back().unwrap(), "c");

        list.pop_front();
        list.pop_back();
        assert!(list.empty());
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut list = SinglyLinkedList::new();
        list.push_back("one");
        list.push_back("two \"quoted\"");
        list.push_back("three\\end");

        let txt = "test_singly.txt";
        let bin = "test_singly.bin";

        list.save_text(txt).unwrap();
        let mut l_txt = SinglyLinkedList::new();
        l_txt.load_text(txt).unwrap();
        assert_eq!(l_txt.size(), 3);
        assert_eq!(l_txt.get_front().unwrap(), "one");
        assert_eq!(l_txt.get_back().unwrap(), "three\\end");

        list.save_binary(bin).unwrap();
        let mut l_bin = SinglyLinkedList::new();
        l_bin.load_binary(bin).unwrap();
        assert_eq!(l_bin.size(), 3);
        assert_eq!(l_bin.get_front().unwrap(), "one");
        assert_eq!(l_bin.get_back().unwrap(), "three\\end");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod doubly_list_tests {
    use super::cleanup;
    use super::list::DoublyLinkedList;

    #[test]
    fn push_pop_insert_remove() {
        let mut list = DoublyLinkedList::new();
        assert!(list.empty());

        list.push_front("b");
        list.push_back("d");
        let node_b = list.find("b");
        list.insert_before(node_b, "a");
        list.insert_after(node_b, "c");
        assert_eq!(list.size(), 4);
        assert_eq!(list.get_front().unwrap(), "a");
        assert_eq!(list.get_back().unwrap(), "d");

        let node_c = list.find("c");
        list.remove_before(node_c);
        list.remove_after(node_c);
        assert_eq!(list.size(), 2);
        assert_eq!(list.get_front().unwrap(), "a");
        assert_eq!(list.get_back().unwrap(), "c");

        assert!(list.remove_by_value("a"));
        assert!(!list.remove_by_value("nope"));
        list.pop_back();
        assert!(list.empty());
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut list = DoublyLinkedList::new();
        list.push_back("first");
        list.push_back("second");
        list.push_back("third");

        let txt = "test_doubly.txt";
        let bin = "test_doubly.bin";

        list.save_text(txt).unwrap();
        let mut l_txt = DoublyLinkedList::new();
        l_txt.load_text(txt).unwrap();
        assert_eq!(l_txt.size(), 3);
        assert_eq!(l_txt.get_front().unwrap(), "first");
        assert_eq!(l_txt.get_back().unwrap(), "third");

        list.save_binary(bin).unwrap();
        let mut l_bin = DoublyLinkedList::new();
        l_bin.load_binary(bin).unwrap();
        assert_eq!(l_bin.size(), 3);
        assert_eq!(l_bin.get_front().unwrap(), "first");
        assert_eq!(l_bin.get_back().unwrap(), "third");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod array_tests {
    use super::array::Array;
    use super::cleanup;

    #[test]
    fn operations_and_bounds() {
        let mut arr = Array::new(3);
        assert!(arr.empty());
        assert_eq!(arr.max_capacity(), 3);
        assert!(arr.get(0).is_err());

        arr.push_back("a").unwrap();
        arr.push_back("c").unwrap();
        arr.insert_at(1, "b").unwrap();
        assert_eq!(arr.length(), 3);
        assert!(arr.push_back("overflow").is_err());
        assert_eq!(arr.get(0).unwrap(), "a");
        assert_eq!(arr.get(1).unwrap(), "b");
        assert_eq!(arr.get(2).unwrap(), "c");

        arr.replace(1, "B").unwrap();
        assert_eq!(arr.get(1).unwrap(), "B");

        arr.remove_at(0).unwrap();
        assert_eq!(arr.length(), 2);
        assert_eq!(arr.get(0).unwrap(), "B");
        assert_eq!(arr.get(1).unwrap(), "c");
        assert!(arr.remove_at(5).is_err());
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut arr = Array::new(5);
        arr.push_back("elem1").unwrap();
        arr.push_back("elem \"2\"").unwrap();

        let txt = "test_array.txt";
        let bin = "test_array.bin";

        arr.save_text(txt).unwrap();
        let mut a_txt = Array::new(1);
        a_txt.load_text(txt).unwrap();
        assert_eq!(a_txt.max_capacity(), 5);
        assert_eq!(a_txt.length(), 2);
        assert_eq!(a_txt.get(0).unwrap(), "elem1");
        assert_eq!(a_txt.get(1).unwrap(), "elem \"2\"");

        arr.save_binary(bin).unwrap();
        let mut a_bin = Array::new(1);
        a_bin.load_binary(bin).unwrap();
        assert_eq!(a_bin.max_capacity(), 5);
        assert_eq!(a_bin.length(), 2);
        assert_eq!(a_bin.get(0).unwrap(), "elem1");
        assert_eq!(a_bin.get(1).unwrap(), "elem \"2\"");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod hash_chaining_tests {
    use super::cleanup;
    use super::hash_chaining::HashTableChaining;

    #[test]
    fn insert_update_find_remove() {
        let mut ht = HashTableChaining::new(8);
        assert_eq!(ht.find("missing"), "");

        ht.insert("key1", "val1");
        ht.insert("key2", "val2");
        ht.insert("key1", "updated");
        assert_eq!(ht.find("key1"), "updated");
        assert_eq!(ht.find("key2"), "val2");

        assert!(ht.remove("key1"));
        assert!(!ht.remove("key1"));
        assert_eq!(ht.find("key1"), "");
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut ht = HashTableChaining::new(8);
        ht.insert("alpha", "1");
        ht.insert("beta", "2 \"q\"");
        ht.insert("gamma", "3\\x");

        let txt = "test_hash.txt";
        let bin = "test_hash.bin";

        ht.save_text(txt).unwrap();
        let mut h_txt = HashTableChaining::new(2);
        h_txt.load_text(txt).unwrap();
        assert_eq!(h_txt.find("alpha"), "1");
        assert_eq!(h_txt.find("beta"), "2 \"q\"");
        assert_eq!(h_txt.find("gamma"), "3\\x");

        ht.save_binary(bin).unwrap();
        let mut h_bin = HashTableChaining::new(2);
        h_bin.load_binary(bin).unwrap();
        assert_eq!(h_bin.find("alpha"), "1");
        assert_eq!(h_bin.find("beta"), "2 \"q\"");
        assert_eq!(h_bin.find("gamma"), "3\\x");

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod avl_tests {
    use super::avl::AVLTree;
    use super::cleanup;

    #[test]
    fn insert_search_remove_and_balance() {
        let mut tree = AVLTree::new();
        assert!(tree.empty());
        assert!(tree.min().is_err());

        for v in [30, 20, 40, 10, 25, 35, 50, 5] {
            tree.insert(v);
        }
        tree.insert(25);
        assert_eq!(tree.size(), 8);
        assert_eq!(tree.min().unwrap(), 5);
        assert!(tree.search(35));
        assert!(!tree.search(999));
        assert!(tree.height() <= 4);

        assert!(tree.remove(20));
        assert!(tree.remove(30));
        assert!(!tree.remove(999));
        assert_eq!(tree.size(), 6);
        assert!(!tree.search(20));
        assert!(!tree.search(30));
        assert!(tree.search(25));
    }

    #[test]
    fn clone_and_clear() {
        let mut tree = AVLTree::new();
        tree.insert(10);
        tree.insert(5);
        tree.insert(15);

        let mut c = tree.clone();
        c.remove(10);
        assert!(tree.search(10));
        assert!(!c.search(10));

        tree.clear();
        assert!(tree.empty());
        assert_eq!(tree.size(), 0);
    }

    #[test]
    fn serialize_text_and_binary() {
        let mut tree = AVLTree::new();
        for v in [42, 10, 100, -5, 17] {
            tree.insert(v);
        }

        let txt = "test_avl.txt";
        let bin = "test_avl.bin";

        tree.save_text(txt).unwrap();
        let mut t_txt = AVLTree::new();
        t_txt.load_text(txt).unwrap();
        assert_eq!(t_txt.size(), 5);
        assert_eq!(t_txt.min().unwrap(), -5);
        assert!(t_txt.search(42));
        assert!(t_txt.search(100));

        tree.save_binary(bin).unwrap();
        let mut t_bin = AVLTree::new();
        t_bin.load_binary(bin).unwrap();
        assert_eq!(t_bin.size(), 5);
        assert_eq!(t_bin.min().unwrap(), -5);
        assert!(t_bin.search(42));
        assert!(t_bin.search(100));

        cleanup(txt);
        cleanup(bin);
    }
}

#[cfg(test)]
mod extra_coverage_tests {
    use super::array::Array;
    use super::avl::AVLTree;
    use super::hash_chaining::HashTableChaining;
    use super::list::DoublyLinkedList;
    use super::queue::Queue;
    use super::single_list::SinglyLinkedList;
    use super::stack::Stack;
    use std::ptr;

    #[test]
    fn stack_extra() {
        let mut s = Stack::default();
        s.push("x");
        s.print();
        assert!(s.load_text("nonexistent_file_xyz.txt").is_err());
        assert!(s.load_binary("nonexistent_file_xyz.bin").is_err());
    }

    #[test]
    fn queue_extra() {
        let mut q = Queue::default();
        q.push("x");
        q.print();
        q.clear();
        assert!(q.empty());
        assert!(q.load_text("nonexistent_file_xyz.txt").is_err());
        assert!(q.load_binary("nonexistent_file_xyz.bin").is_err());
    }

    #[test]
    fn single_list_extra() {
        let mut list = SinglyLinkedList::default();
        list.pop_front();
        list.pop_back();
        list.insert_after(ptr::null_mut(), "x");
        list.insert_before(ptr::null_mut(), "x");
        list.remove_after(ptr::null_mut());
        list.remove_before(ptr::null_mut());
        assert!(!list.remove_by_value("x"));

        list.push_front("only");
        let n_only = list.find_by_value("only");
        list.insert_before(n_only, "head");
        list.remove_before(n_only);
        list.pop_back();
        assert!(list.empty());

        list.push_back("a");
        list.push_back("b");
        list.push_back("c");
        let c = list.clone();
        assert_eq!(c.size(), 3);
        list.print();
        assert!(list.remove_by_value("b"));
        assert!(list.remove_by_value("a"));
        assert!(list.remove_by_value("c"));
        assert!(list.empty());
    }

    #[test]
    fn doubly_list_extra() {
        let mut list = DoublyLinkedList::default();
        assert!(list.get_front().is_err());
        assert!(list.get_back().is_err());
        list.pop_front();
        list.pop_back();
        list.insert_after(ptr::null_mut(), "x");
        list.insert_before(ptr::null_mut(), "x");
        list.remove_after(ptr::null_mut());
        list.remove_before(ptr::null_mut());

        list.push_back("a");
        let a = list.find("a");
        list.insert_after(a, "b");
        list.insert_before(a, "z");
        list.remove_after(list.find("b"));
        list.remove_before(list.find("z"));
        list.print_forward();
        list.print_backward();

        let c = list.clone();
        assert_eq!(c.size(), 3);

        assert!(list.remove_by_value("b"));
        assert!(list.remove_by_value("z"));
        assert!(list.remove_by_value("a"));
        assert!(list.empty());
    }

    #[test]
    fn array_extra() {
        let mut zero = Array::new(0);
        assert!(zero.push_back("a").is_err());

        let mut arr = Array::new(4);
        arr.push_back("1").unwrap();
        arr.push_back("2").unwrap();
        arr.print();
        assert!(arr.insert_at(5, "x").is_err());
        assert!(arr.replace(5, "x").is_err());

        let c = arr.clone();
        assert_eq!(c.length(), 2);
        assert_eq!(c.get(0).unwrap(), "1");
    }

    #[test]
    fn hash_chaining_extra() {
        let mut empty_ht = HashTableChaining::new(0);
        empty_ht.insert("a", "1");
        assert_eq!(empty_ht.find("a"), "");
        assert!(!empty_ht.remove("a"));

        let mut ht = HashTableChaining::new(4);
        for i in 0..12 {
            ht.insert(format!("k{}", i), format!("v{}", i));
        }
        ht.debug_print();
        for i in 0..12 {
            assert!(ht.remove(&format!("k{}", i)));
        }
    }

    #[test]
    fn avl_extra() {
        let mut tree = AVLTree::default();
        // Провоцируем все 4 вида поворотов (LL, RR, LR, RL)
        for v in [30, 20, 10, 40, 50, 35, 32, 15, 17] {
            tree.insert(v);
        }
        tree.print();
        assert!(tree.remove(15));
        assert!(tree.remove(35));
        assert!(tree.remove(30));
        assert!(tree.size() > 0);
    }
}
