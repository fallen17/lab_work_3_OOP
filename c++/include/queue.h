#ifndef QUEUE_H
#define QUEUE_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

namespace queue {
    class Queue {
    private:
        struct Node {
            std::string data;
            Node* next;
        };

        Node* head{nullptr};
        Node* tail{nullptr};
        size_t count{0};

        void clear();

    public:
        Queue();
        Queue(const Queue& other);
        Queue& operator=(const Queue& other);
        ~Queue();

        void push(const std::string& value);
        void pop();
        [[nodiscard]] std::string front() const;
        [[nodiscard]] std::string back() const;
        [[nodiscard]] bool empty() const;
        [[nodiscard]] size_t size() const;
        void print() const;
        void saveText(const std::string& filename) const;
        void loadText(const std::string& filename);
        void saveBinary(const std::string& filename) const;
        void loadBinary(const std::string& filename);
    };
}

#endif