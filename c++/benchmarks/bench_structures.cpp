#include <benchmark/benchmark.h>
#include <string>

#include "../include/stack.h"
#include "../include/queue.h"
#include "../include/array.h"
#include "../include/single_list.h"
#include "../include/list.h"
#include "../include/AVL.h"
#include "../include/hash_chaining.h"

static void BM_StackPush(benchmark::State& state) {
    const int64_t n = state.range(0);
    for (auto _ : state) {
        stack::Stack s;
        for (int64_t i = 0; i < n; ++i) {
            s.push("item");
        }
        benchmark::ClobberMemory();
    }
}
BENCHMARK(BM_StackPush)->Arg(1000)->Arg(10000);

static void BM_QueuePushPop(benchmark::State& state) {
    const int64_t n = state.range(0);
    for (auto _ : state) {
        queue::Queue q;
        for (int64_t i = 0; i < n; ++i) {
            q.push("item");
        }
        for (int64_t i = 0; i < n; ++i) {
            q.pop();
        }
        benchmark::ClobberMemory();
    }
}
BENCHMARK(BM_QueuePushPop)->Arg(1000)->Arg(10000);

static void BM_ArrayPushBack(benchmark::State& state) {
    const size_t n = (size_t)state.range(0);
    for (auto _ : state) {
        Array arr(n);
        for (size_t i = 0; i < n; ++i) {
            arr.push_back("item");
        }
        benchmark::ClobberMemory();
    }
}
BENCHMARK(BM_ArrayPushBack)->Arg(1000)->Arg(10000);

static void BM_SinglyListPushFront(benchmark::State& state) {
    const int64_t n = state.range(0);
    for (auto _ : state) {
        singly::SinglyLinkedList list;
        for (int64_t i = 0; i < n; ++i) {
            list.push_front("item");
        }
        benchmark::ClobberMemory();
    }
}
BENCHMARK(BM_SinglyListPushFront)->Arg(1000)->Arg(10000);

static void BM_DoublyListPushBack(benchmark::State& state) {
    const int64_t n = state.range(0);
    for (auto _ : state) {
        doubly::DoublyLinkedList list;
        for (int64_t i = 0; i < n; ++i) {
            list.push_back("item");
        }
        benchmark::ClobberMemory();
    }
}
BENCHMARK(BM_DoublyListPushBack)->Arg(1000)->Arg(10000);

static void BM_AVLInsertAndSearch(benchmark::State& state) {
    const int n = (int)state.range(0);
    AVL::AVLTree tree;
    for (int i = 0; i < n; ++i) {
        tree.insert(i);
    }

    for (auto _ : state) {
        benchmark::DoNotOptimize(tree.search(n / 2));
    }
}
BENCHMARK(BM_AVLInsertAndSearch)->Arg(1000)->Arg(10000);

static void BM_HashTableFind(benchmark::State& state) {
    const int n = (int)state.range(0);
    HashTableChaining ht(1024);
    for (int i = 0; i < n; ++i) {
        ht.insert("key_" + std::to_string(i), "value");
    }

    const std::string target = "key_" + std::to_string(n / 2);
    for (auto _ : state) {
        benchmark::DoNotOptimize(ht.find(target));
    }
}
BENCHMARK(BM_HashTableFind)->Arg(1000)->Arg(10000);

BENCHMARK_MAIN();