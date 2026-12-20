#ifndef STACK_H
#define STACK_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

namespace stack {
    class Stack {
    private:
        struct Node {
            std::string data;
            Node* next;
        };

        Node* head{nullptr};
        size_t count{0};

        void clear();

    public:
        Stack();
        Stack(const Stack& other);
        Stack& operator=(const Stack& other);
        ~Stack();

        void push(const std::string& value);
        void pop();
        [[nodiscard]] std::string top() const;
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