mod array;
mod avl;
mod hash_chaining;
mod list;
mod queue;
mod single_list;
mod stack;

use std::fs;
use std::hint::black_box;
use std::time::Instant;

use array::Array;
use avl::AVLTree;
use hash_chaining::HashTableChaining;
use list::DoublyLinkedList;
use queue::Queue;
use single_list::SinglyLinkedList;
use stack::Stack;

const N: usize = 50_000;
const N_SEARCH: usize = 10_000;
const N_SER: usize = 20_000;

fn bench_ms<F: FnOnce()>(label: &str, f: F) {
    let start = Instant::now();
    f();
    let elapsed = start.elapsed();
    println!("  {:<30} {:>8.3} ms", label, elapsed.as_secs_f64() * 1000.0);
}

fn file_size(path: &str) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

fn cleanup(path: &str) {
    let _ = fs::remove_file(path);
}

fn main() {
    println!("=== Benchmark (Rust, release) ===");
    println!("N = {}, N_SEARCH = {}, N_SER = {}\n", N, N_SEARCH, N_SER);

    println!("[Stack]");
    let mut stack = Stack::new();
    bench_ms("push N", || {
        for i in 0..N {
            stack.push(format!("val_{}", i));
        }
    });
    bench_ms("top + pop N", || {
        for _ in 0..N {
            black_box(stack.top().ok());
            let _ = stack.pop();
        }
    });
    for i in 0..N_SER {
        stack.push(format!("val_{}", i));
    }
    let st_txt = "bench_stack.txt";
    let st_bin = "bench_stack.bin";
    bench_ms("save_text", || stack.save_text(st_txt).unwrap());
    bench_ms("load_text", || {
        let mut s = Stack::new();
        s.load_text(st_txt).unwrap();
    });
    bench_ms("save_binary", || stack.save_binary(st_bin).unwrap());
    bench_ms("load_binary", || {
        let mut s = Stack::new();
        s.load_binary(st_bin).unwrap();
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(st_txt),
        file_size(st_bin)
    );
    cleanup(st_txt);
    cleanup(st_bin);

    println!("[Queue]");
    let mut queue = Queue::new();
    bench_ms("push N", || {
        for i in 0..N {
            queue.push(format!("val_{}", i));
        }
    });
    bench_ms("front + pop N", || {
        for _ in 0..N {
            black_box(queue.front().ok());
            let _ = queue.pop();
        }
    });
    for i in 0..N_SER {
        queue.push(format!("val_{}", i));
    }
    let q_txt = "bench_queue.txt";
    let q_bin = "bench_queue.bin";
    bench_ms("save_text", || queue.save_text(q_txt).unwrap());
    bench_ms("load_text", || {
        let mut q = Queue::new();
        q.load_text(q_txt).unwrap();
    });
    bench_ms("save_binary", || queue.save_binary(q_bin).unwrap());
    bench_ms("load_binary", || {
        let mut q = Queue::new();
        q.load_binary(q_bin).unwrap();
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(q_txt),
        file_size(q_bin)
    );
    cleanup(q_txt);
    cleanup(q_bin);

    println!("[SinglyLinkedList]");
    let mut slist = SinglyLinkedList::new();
    bench_ms("push_front N", || {
        for i in 0..N {
            slist.push_front(format!("val_{}", i));
        }
    });
    bench_ms("find_by_value N_SEARCH", || {
        for i in 0..N_SEARCH {
            black_box(slist.find_by_value(&format!("val_{}", i * 3)));
        }
    });
    bench_ms("pop_front N", || {
        for _ in 0..N {
            slist.pop_front();
        }
    });
    for i in 0..N_SER {
        slist.push_front(format!("val_{}", i));
    }
    let sl_txt = "bench_singly.txt";
    let sl_bin = "bench_singly.bin";
    bench_ms("save_text", || slist.save_text(sl_txt).unwrap());
    bench_ms("save_binary", || slist.save_binary(sl_bin).unwrap());
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(sl_txt),
        file_size(sl_bin)
    );
    cleanup(sl_txt);
    cleanup(sl_bin);

    println!("[DoublyLinkedList]");
    let mut dlist = DoublyLinkedList::new();
    bench_ms("push_back N", || {
        for i in 0..N {
            dlist.push_back(format!("val_{}", i));
        }
    });
    bench_ms("find N_SEARCH", || {
        for i in 0..N_SEARCH {
            black_box(dlist.find(&format!("val_{}", i * 3)));
        }
    });
    bench_ms("pop_back N", || {
        for _ in 0..N {
            dlist.pop_back();
        }
    });
    for i in 0..N_SER {
        dlist.push_back(format!("val_{}", i));
    }
    let dl_txt = "bench_doubly.txt";
    let dl_bin = "bench_doubly.bin";
    bench_ms("save_text", || dlist.save_text(dl_txt).unwrap());
    bench_ms("load_text", || {
        let mut l = DoublyLinkedList::new();
        l.load_text(dl_txt).unwrap();
    });
    bench_ms("save_binary", || dlist.save_binary(dl_bin).unwrap());
    bench_ms("load_binary", || {
        let mut l = DoublyLinkedList::new();
        l.load_binary(dl_bin).unwrap();
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(dl_txt),
        file_size(dl_bin)
    );
    cleanup(dl_txt);
    cleanup(dl_bin);

    println!("[Array]");
    let mut arr = Array::new(N);
    bench_ms("push_back N", || {
        for i in 0..N {
            let _ = arr.push_back(format!("val_{}", i));
        }
    });
    bench_ms("get N", || {
        for i in 0..N {
            black_box(arr.get(i).ok());
        }
    });
    bench_ms("replace N", || {
        for i in 0..N {
            let _ = arr.replace(i, format!("new_{}", i));
        }
    });
    let ar_txt = "bench_array.txt";
    let ar_bin = "bench_array.bin";
    bench_ms("save_text", || arr.save_text(ar_txt).unwrap());
    bench_ms("load_text", || {
        let mut a = Array::new(1);
        a.load_text(ar_txt).unwrap();
    });
    bench_ms("save_binary", || arr.save_binary(ar_bin).unwrap());
    bench_ms("load_binary", || {
        let mut a = Array::new(1);
        a.load_binary(ar_bin).unwrap();
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(ar_txt),
        file_size(ar_bin)
    );
    cleanup(ar_txt);
    cleanup(ar_bin);

    println!("[HashTableChaining]");
    let mut ht = HashTableChaining::new(10_007);
    bench_ms("insert N", || {
        for i in 0..N {
            ht.insert(format!("key_{}", i), format!("val_{}", i));
        }
    });
    bench_ms("find N", || {
        for i in 0..N {
            black_box(ht.find(&format!("key_{}", i)));
        }
    });
    bench_ms("remove N", || {
        for i in 0..N {
            black_box(ht.remove(&format!("key_{}", i)));
        }
    });
    for i in 0..N_SER {
        ht.insert(format!("key_{}", i), format!("val_{}", i));
    }
    let ht_txt = "bench_hash.txt";
    let ht_bin = "bench_hash.bin";
    bench_ms("save_text", || ht.save_text(ht_txt).unwrap());
    bench_ms("load_text", || {
        let mut h = HashTableChaining::new(2);
        h.load_text(ht_txt).unwrap();
    });
    bench_ms("save_binary", || ht.save_binary(ht_bin).unwrap());
    bench_ms("load_binary", || {
        let mut h = HashTableChaining::new(2);
        h.load_binary(ht_bin).unwrap();
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(ht_txt),
        file_size(ht_bin)
    );
    cleanup(ht_txt);
    cleanup(ht_bin);

    println!("[AVLTree]");
    let mut tree = AVLTree::new();
    bench_ms("insert N", || {
        for i in 0..N as i32 {
            tree.insert(i);
        }
    });
    bench_ms("search N", || {
        for i in 0..N as i32 {
            black_box(tree.search(i));
        }
    });
    let av_txt = "bench_avl.txt";
    let av_bin = "bench_avl.bin";
    bench_ms("save_text", || tree.save_text(av_txt).unwrap());
    bench_ms("load_text", || {
        let mut t = AVLTree::new();
        t.load_text(av_txt).unwrap();
    });
    bench_ms("save_binary", || tree.save_binary(av_bin).unwrap());
    bench_ms("load_binary", || {
        let mut t = AVLTree::new();
        t.load_binary(av_bin).unwrap();
    });
    bench_ms("remove N", || {
        for i in 0..N as i32 {
            black_box(tree.remove(i));
        }
    });
    println!(
        "  file sizes: text = {} B, binary = {} B\n",
        file_size(av_txt),
        file_size(av_bin)
    );
    cleanup(av_txt);
    cleanup(av_bin);
}
