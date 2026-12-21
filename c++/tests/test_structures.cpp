#include <gtest/gtest.h>
#include <sstream>
#include <iostream>
#include <cstdio>

#include "../include/stack.h"
#include "../include/queue.h"
#include "../include/array.h"
#include "../include/single_list.h"
#include "../include/list.h"
#include "../include/AVL.h"
#include "../include/hash_chaining.h"

template <typename Func>
std::string captureStdout(Func fn) {
    std::streambuf* old = std::cout.rdbuf();
    std::ostringstream oss;
    std::cout.rdbuf(oss.rdbuf());
    fn();
    std::cout.rdbuf(old);
    return oss.str();
}

TEST(StackTest, BasicOperationsAndExceptions) {
    stack::Stack s;
    EXPECT_TRUE(s.empty());
    EXPECT_EQ(s.size(), 0);
    EXPECT_THROW(s.pop(), std::underflow_error);
    EXPECT_THROW(s.top(), std::underflow_error);

    s.push("one");
    s.push("two");
    s.push("three");
    EXPECT_FALSE(s.empty());
    EXPECT_EQ(s.size(), 3);
    EXPECT_EQ(s.top(), "three");

    std::string out = captureStdout([&]() { s.print(); });
    EXPECT_NE(out.find("three"), std::string::npos);

    captureStdout([&]() { s.pop(); });
    EXPECT_EQ(s.top(), "two");
    EXPECT_EQ(s.size(), 2);
}

TEST(StackTest, CopyAndAssignment) {
    stack::Stack empty_s;
    stack::Stack copy_empty(empty_s);
    EXPECT_TRUE(copy_empty.empty());

    stack::Stack s1;
    s1.push("A");
    s1.push("B");

    stack::Stack s2(s1);
    EXPECT_EQ(s2.size(), 2);
    EXPECT_EQ(s2.top(), "B");

    stack::Stack s3;
    s3.push("X");
    s3 = s1;
    s3 = s3;
    EXPECT_EQ(s3.size(), 2);

    captureStdout([&]() { s1.pop(); });
    EXPECT_EQ(s1.top(), "A");
    EXPECT_EQ(s2.top(), "B");
    EXPECT_EQ(s3.top(), "B");
}

TEST(QueueTest, BasicOperationsAndExceptions) {
    queue::Queue q;
    EXPECT_TRUE(q.empty());
    EXPECT_EQ(q.size(), 0);
    EXPECT_THROW(q.pop(), std::underflow_error);
    EXPECT_THROW(q.front(), std::underflow_error);
    EXPECT_THROW(q.back(), std::underflow_error);

    q.push("first");
    q.push("second");
    EXPECT_FALSE(q.empty());
    EXPECT_EQ(q.size(), 2);
    EXPECT_EQ(q.front(), "first");
    EXPECT_EQ(q.back(), "second");

    std::string out = captureStdout([&]() { q.print(); });
    EXPECT_NE(out.find("first"), std::string::npos);

    q.pop();
    EXPECT_EQ(q.front(), "second");
    EXPECT_EQ(q.back(), "second");
    q.pop();
    EXPECT_TRUE(q.empty());
}

TEST(QueueTest, CopyAndAssignment) {
    queue::Queue q1;
    q1.push("10");
    q1.push("20");

    queue::Queue q2(q1);
    queue::Queue q3;
    q3 = q1;
    q3 = q3;

    q1.pop();
    EXPECT_EQ(q1.front(), "20");
    EXPECT_EQ(q2.front(), "10");
    EXPECT_EQ(q3.front(), "10");
}

TEST(ArrayTest, OperationsBoundariesAndExceptions) {
    Array arr(3);
    EXPECT_TRUE(arr.empty());
    EXPECT_EQ(arr.length(), 0);
    EXPECT_EQ(arr.max_capacity(), 3);
    EXPECT_THROW(arr.get(0), std::out_of_range);
    EXPECT_THROW(arr.remove_at(0), std::out_of_range);
    EXPECT_THROW(arr.replace(0, "x"), std::out_of_range);
    EXPECT_THROW(arr.insert_at(1, "x"), std::out_of_range);

    arr.push_back("a");
    arr.push_back("c");
    arr.insert_at(1, "b");
    EXPECT_EQ(arr.length(), 3);
    EXPECT_EQ(arr.get(0), "a");
    EXPECT_EQ(arr.get(1), "b");
    EXPECT_EQ(arr.get(2), "c");

    EXPECT_THROW(arr.push_back("d"), std::overflow_error);
    EXPECT_THROW(arr.insert_at(0, "d"), std::overflow_error);

    arr.replace(1, "B");
    EXPECT_EQ(arr.get(1), "B");

    std::string out = captureStdout([&]() { arr.print(); });
    EXPECT_NE(out.find("max_capacity: 3"), std::string::npos);

    arr.remove_at(1);
    EXPECT_EQ(arr.length(), 2);
    EXPECT_EQ(arr.get(1), "c");
}

TEST(ArrayTest, CopyAndAssignment) {
    Array a1(4);
    a1.push_back("x");
    a1.push_back("y");

    Array a2(a1);
    Array a3(1);
    a3 = a1;
    a3 = a3;

    a1.replace(0, "z");
    EXPECT_EQ(a2.get(0), "x");
    EXPECT_EQ(a3.get(0), "x");
}

TEST(SinglyLinkedListTest, InsertRemoveAndSearch) {
    singly::SinglyLinkedList list;
    EXPECT_TRUE(list.empty());
    EXPECT_THROW(list.get_front(), std::underflow_error);
    EXPECT_THROW(list.get_back(), std::underflow_error);

    list.pop_front();
    list.pop_back();
    list.insert_after(nullptr, "x");
    list.insert_before(nullptr, "x");
    list.remove_after(nullptr);
    list.remove_before(nullptr);
    EXPECT_FALSE(list.remove_by_value("none"));

    list.push_back("b");
    list.push_front("a");
    list.push_back("d");
    EXPECT_EQ(list.size(), 3);
    EXPECT_EQ(list.get_front(), "a");
    EXPECT_EQ(list.get_back(), "d");

    auto* node_b = list.find_by_value("b");
    ASSERT_NE(node_b, nullptr);
    EXPECT_EQ(list.find_by_value("missing"), nullptr);

    list.insert_after(node_b, "c");
    list.insert_before(list.find_by_value("a"), "start");
    list.insert_before(node_b, "pre_b");
    EXPECT_EQ(list.size(), 6);

    list.remove_after(node_b);
    list.remove_before(list.find_by_value("a"));
    list.remove_before(node_b);
    EXPECT_EQ(list.size(), 3);

    EXPECT_TRUE(list.remove_by_value("b"));
    EXPECT_TRUE(list.remove_by_value("a"));
    EXPECT_FALSE(list.remove_by_value("z"));
    list.pop_back();
    EXPECT_TRUE(list.empty());

    list.push_front("x");
    list.push_back("y");
    std::string out = captureStdout([&]() { list.print(); });
    EXPECT_NE(out.find("x"), std::string::npos);
    list.pop_back();
    list.pop_front();
    EXPECT_TRUE(list.empty());

    list.push_back("only");
    auto* only = list.find_by_value("only");
    list.remove_after(only);
    EXPECT_EQ(list.size(), 1);

    singly::SinglyLinkedList::Node fake{"fake", nullptr};
    list.insert_before(&fake, "nope");
    list.remove_before(&fake);
    EXPECT_EQ(list.size(), 1);

    list.push_back("second");
    list.remove_before(list.find_by_value("second"));
    EXPECT_EQ(list.size(), 1);
    EXPECT_EQ(list.get_front(), "second");

}

TEST(SinglyLinkedListTest, CopyAndAssignment) {
    singly::SinglyLinkedList empty_l;
    singly::SinglyLinkedList copy_empty(empty_l);
    EXPECT_TRUE(copy_empty.empty());

    singly::SinglyLinkedList l1;
    l1.push_back("1");
    l1.push_back("2");

    singly::SinglyLinkedList l2(l1);
    singly::SinglyLinkedList l3;
    l3 = l1;
    l3 = l3;

    l1.pop_front();
    EXPECT_EQ(l2.get_front(), "1");
    EXPECT_EQ(l3.get_front(), "1");
}

TEST(DoublyLinkedListTest, InsertRemoveAndPrint) {
    doubly::DoublyLinkedList list;
    EXPECT_TRUE(list.empty());
    EXPECT_THROW(list.get_front(), std::underflow_error);
    EXPECT_THROW(list.get_back(), std::underflow_error);

    list.pop_front();
    list.pop_back();
    list.insert_after(nullptr, "x");
    list.insert_before(nullptr, "x");
    list.remove_after(nullptr);
    list.remove_before(nullptr);
    EXPECT_FALSE(list.remove_by_value("none"));

    list.push_front("b");
    list.push_back("d");
    auto* node_b = list.find("b");
    auto* node_d = list.find("d");
    ASSERT_NE(node_b, nullptr);
    ASSERT_NE(node_d, nullptr);

    list.insert_after(node_d, "e");
    list.insert_after(node_b, "c");
    list.insert_before(node_b, "a");
    list.insert_before(node_d, "pre_d");
    EXPECT_EQ(list.size(), 6);
    EXPECT_EQ(list.get_front(), "a");
    EXPECT_EQ(list.get_back(), "e");

    list.remove_after(node_d);
    list.remove_after(node_b);
    list.remove_before(node_b);
    list.remove_before(node_d);
    EXPECT_EQ(list.size(), 2);

    std::string out_f = captureStdout([&]() { list.print_forward(); });
    std::string out_b = captureStdout([&]() { list.print_backward(); });
    EXPECT_NE(out_f.find("forward"), std::string::npos);
    EXPECT_NE(out_b.find("backward"), std::string::npos);

    list.push_back("f");
    EXPECT_TRUE(list.remove_by_value("d"));
    EXPECT_TRUE(list.remove_by_value("b"));
    EXPECT_TRUE(list.remove_by_value("f"));
    EXPECT_TRUE(list.empty());

    list.push_back("one");
    list.push_back("two");
    EXPECT_TRUE(list.remove_by_value("two"));
    EXPECT_EQ(list.size(), 1);

    list.pop_back();
    EXPECT_TRUE(list.empty());

    list.push_back("single");
    auto* single = list.find("single");
    list.remove_after(single);
    list.remove_before(single);
    EXPECT_EQ(list.size(), 1);

}

TEST(DoublyLinkedListTest, CopyAndAssignment) {
    doubly::DoublyLinkedList l1;
    l1.push_back("alpha");
    l1.push_back("beta");

    doubly::DoublyLinkedList l2(l1);
    doubly::DoublyLinkedList l3;
    l3 = l1;
    l3 = l3;

    l1.pop_back();
    EXPECT_EQ(l2.get_back(), "beta");
    EXPECT_EQ(l3.get_back(), "beta");
}

TEST(AVLTreeTest, AllRotationsSearchAndRemove) {
    AVL::AVLTree tree;
    EXPECT_TRUE(tree.empty());
    EXPECT_EQ(tree.height(), 0);
    EXPECT_THROW(tree.min(), std::underflow_error);

    tree.insert(30);
    tree.insert(20);
    tree.insert(10);
    EXPECT_EQ(tree.height(), 2);
    EXPECT_EQ(tree.min(), 10);

    tree.insert(40);
    tree.insert(50);

    tree.insert(5);
    tree.insert(7);
    tree.insert(60);
    tree.insert(55);

    size_t prev_size = tree.size();
    tree.insert(30);
    EXPECT_EQ(tree.size(), prev_size);

    EXPECT_TRUE(tree.search(55));
    EXPECT_FALSE(tree.search(999));

    std::string out = captureStdout([&]() { tree.print(); });
    EXPECT_NE(out.find("20"), std::string::npos);

    EXPECT_FALSE(tree.remove(999));
    EXPECT_TRUE(tree.remove(7));
    EXPECT_TRUE(tree.remove(60));
    EXPECT_TRUE(tree.remove(20));

    AVL::AVLTree copy_tree(tree);
    AVL::AVLTree assign_tree;
    assign_tree = tree;
    assign_tree = assign_tree;
    EXPECT_EQ(copy_tree.size(), tree.size());
    EXPECT_EQ(assign_tree.size(), tree.size());

    tree.clear();
    EXPECT_TRUE(tree.empty());
    EXPECT_EQ(tree.size(), 0);
}

TEST(HashTableChainingTest, InsertFindUpdateRemoveAndCollisions) {
    HashTableChaining ht(2);

    EXPECT_EQ(ht.find("absent"), "");
    EXPECT_FALSE(ht.remove("absent"));

    ht.insert("k1", "v1");
    ht.insert("k2", "v2");
    ht.insert("k3", "v3");
    ht.insert("k4", "v4");

    EXPECT_EQ(ht.find("k1"), "v1");
    EXPECT_EQ(ht.find("k3"), "v3");

    ht.insert("k2", "v2_updated");
    EXPECT_EQ(ht.find("k2"), "v2_updated");

    std::string out = captureStdout([&]() { ht.debugPrint(); });
    EXPECT_NE(out.find("k2:v2_updated"), std::string::npos);

    EXPECT_TRUE(ht.remove("k3"));
    EXPECT_TRUE(ht.remove("k1"));
    EXPECT_TRUE(ht.remove("k4"));
    EXPECT_TRUE(ht.remove("k2"));
    EXPECT_FALSE(ht.remove("k2"));
    EXPECT_EQ(ht.find("k1"), "");
}

TEST(SerializationTest, AllStructuresTextAndBinary) {
    stack::Stack s;
    s.push("hello world");
    s.push("quoted \"item\"");
    s.saveText("stack.txt");
    s.saveBinary("stack.bin");

    stack::Stack s_txt, s_bin;
    s_txt.loadText("stack.txt");
    s_bin.loadBinary("stack.bin");
    EXPECT_EQ(s_txt.size(), 2);
    EXPECT_EQ(s_txt.top(), "quoted \"item\"");
    EXPECT_EQ(s_bin.top(), "quoted \"item\"");

    queue::Queue q;
    q.push("first");
    q.push("second item");
    q.saveText("queue.txt");
    q.saveBinary("queue.bin");

    queue::Queue q_txt, q_bin;
    q_txt.loadText("queue.txt");
    q_bin.loadBinary("queue.bin");
    EXPECT_EQ(q_txt.front(), "first");
    EXPECT_EQ(q_txt.back(), "second item");
    EXPECT_EQ(q_bin.front(), "first");

    Array arr(5);
    arr.push_back("a b");
    arr.push_back("c");
    arr.saveText("array.txt");
    arr.saveBinary("array.bin");

    Array arr_txt(1), arr_bin(1);
    arr_txt.loadText("array.txt");
    arr_bin.loadBinary("array.bin");
    EXPECT_EQ(arr_txt.length(), 2);
    EXPECT_EQ(arr_txt.get(0), "a b");
    EXPECT_EQ(arr_bin.get(1), "c");

    AVL::AVLTree tree;
    tree.insert(30);
    tree.insert(10);
    tree.insert(50);
    tree.saveText("avl.txt");
    tree.saveBinary("avl.bin");

    AVL::AVLTree t_txt, t_bin;
    t_txt.loadText("avl.txt");
    t_bin.loadBinary("avl.bin");
    EXPECT_EQ(t_txt.size(), 3);
    EXPECT_TRUE(t_txt.search(10));
    EXPECT_TRUE(t_bin.search(50));

    HashTableChaining ht(4);
    ht.insert("user 1", "Alice");
    ht.insert("user 2", "Bob \"B\"");
    ht.saveText("ht.txt");
    ht.saveBinary("ht.bin");

    HashTableChaining ht_txt(1), ht_bin(1);
    ht_txt.loadText("ht.txt");
    ht_bin.loadBinary("ht.bin");
    EXPECT_EQ(ht_txt.find("user 1"), "Alice");
    EXPECT_EQ(ht_bin.find("user 2"), "Bob \"B\"");

    const char* files[] = {
        "stack.txt", "stack.bin", "queue.txt", "queue.bin",
        "array.txt", "array.bin", "avl.txt", "avl.bin",
        "ht.txt", "ht.bin", "slist.txt", "slist.bin",
        "dlist.txt", "dlist.bin"
    };
    for (const char* f : files) std::remove(f);

    singly::SinglyLinkedList sl;
    sl.push_back("first item");
    sl.push_back("quoted \"node\"");
    sl.push_back("");
    sl.saveText("slist.txt");
    sl.saveBinary("slist.bin");

    singly::SinglyLinkedList sl_txt, sl_bin;
    sl_txt.loadText("slist.txt");
    sl_bin.loadBinary("slist.bin");
    EXPECT_EQ(sl_txt.size(), 3);
    EXPECT_EQ(sl_txt.get_front(), "first item");
    EXPECT_EQ(sl_txt.get_back(), "");
    EXPECT_EQ(sl_bin.size(), 3);
    EXPECT_EQ(sl_bin.get_front(), "first item");
    EXPECT_EQ(sl_bin.get_back(), "");

    EXPECT_THROW(sl.saveText("/nonexistent_dir/slist.txt"), std::runtime_error);
    EXPECT_THROW(sl_txt.loadText("missing_slist.txt"), std::runtime_error);
    EXPECT_THROW(sl.saveBinary("/nonexistent_dir/slist.bin"), std::runtime_error);
    EXPECT_THROW(sl_bin.loadBinary("missing_slist.bin"), std::runtime_error);

    doubly::DoublyLinkedList dl;
    dl.push_back("alpha beta");
    dl.push_back("gamma \"delta\"");
    dl.push_back("");
    dl.saveText("dlist.txt");
    dl.saveBinary("dlist.bin");

    doubly::DoublyLinkedList dl_txt, dl_bin;
    dl_txt.loadText("dlist.txt");
    dl_bin.loadBinary("dlist.bin");
    EXPECT_EQ(dl_txt.size(), 3);
    EXPECT_EQ(dl_txt.get_front(), "alpha beta");
    EXPECT_EQ(dl_txt.get_back(), "");
    EXPECT_EQ(dl_bin.size(), 3);
    EXPECT_EQ(dl_bin.get_front(), "alpha beta");
    EXPECT_EQ(dl_bin.get_back(), "");

    EXPECT_THROW(dl.saveText("/nonexistent_dir/dlist.txt"), std::runtime_error);
    EXPECT_THROW(dl_txt.loadText("missing_dlist.txt"), std::runtime_error);
    EXPECT_THROW(dl.saveBinary("/nonexistent_dir/dlist.bin"), std::runtime_error);
    EXPECT_THROW(dl_bin.loadBinary("missing_dlist.bin"), std::runtime_error);
}