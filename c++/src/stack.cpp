#include "../include/stack.h"
#include <iostream>
#include <stdexcept>

namespace stack {
    Stack::Stack()  {}

    Stack::Stack(const Stack& other) : head(nullptr), count(0) {
        if (other.head == nullptr) {
            return;
        }
        head = new Node{other.head->data, nullptr};
        Node* curr_this = head;
        Node* curr_other = other.head->next;
        while (curr_other != nullptr) {
            curr_this->next = new Node{curr_other->data, nullptr};
            curr_this = curr_this->next;
            curr_other = curr_other->next;
        }
        count = other.count;
    }

    Stack& Stack::operator=(const Stack& other) {
        if (this != &other) {
            Stack temp(other);
            std::swap(head, temp.head);
            std::swap(count, temp.count);
        }
        return *this;
    }

    Stack::~Stack() {
        clear();
    }

    void Stack::clear() {
        while (head != nullptr) {
            Node* temp = head;
            head = head->next;
            delete temp;
        }
        count = 0;
    }

    void Stack::push(const std::string& value) {
        Node* new_node = new Node{value, head};
        head = new_node;
        ++count;
    }

    void Stack::pop() {
        if (head == nullptr) {
            throw std::underflow_error("Cannot pop from empty stack");
        }

        Node* temp = head;
        head = head->next;
        delete temp;
        --count;
    }

    std::string Stack::top() const {
        if (head == nullptr) {
            throw std::underflow_error("Stack is empty");
        }
        return head->data;
    }

    bool Stack::empty() const {
        return head == nullptr;
    }

    size_t Stack::size() const {
        return count;
    }

    void Stack::print() const {
        std::cout << "Stack: [ ";
        Node* current = head;
        while (current != nullptr) {
            std::cout << "\"" << current->data << "\" ";
            current = current->next;
        }
        std::cout << "]\n";
    }

    void Stack::saveText(const std::string& filename) const {
        std::ofstream out(filename);
        if (!out.is_open()) throw std::runtime_error("Cannot open file for writing");

        out << count << "\n";
        Node* curr = head;
        while (curr != nullptr) {
            out << std::quoted(curr->data) << "\n";
            curr = curr->next;
        }
    }

    void Stack::loadText(const std::string& filename) {
        std::ifstream in(filename);
        if (!in.is_open()) throw std::runtime_error("Cannot open file for reading");

        clear();
        size_t total = 0;
        in >> total;

        Stack temp;
        std::string val;
        for (size_t i = 0; i < total; ++i) {
            if (in >> std::quoted(val)) {
                temp.push(val);
            }
        }
        while (!temp.empty()) {
            push(temp.top());
            temp.pop();
        }
    }

    void Stack::saveBinary(const std::string& filename) const {
        std::ofstream out(filename, std::ios::binary);
        if (!out.is_open()) throw std::runtime_error("Cannot open binary file for writing");

        uint64_t total = (uint64_t)count;
        out.write((const char*)&total, sizeof(total));

        Node* curr = head;
        while (curr != nullptr) {
            uint64_t len = (uint64_t)curr->data.size();
            out.write((const char*)&len, sizeof(len));
            out.write(curr->data.data(), len);
            curr = curr->next;
        }
    }

    void Stack::loadBinary(const std::string& filename) {
        std::ifstream in(filename, std::ios::binary);
        if (!in.is_open()) throw std::runtime_error("Cannot open binary file for reading");

        clear();
        uint64_t total = 0;
        in.read((char*)&total, sizeof(total));

        Stack temp;
        for (uint64_t i = 0; i < total; ++i) {
            uint64_t len = 0;
            in.read((char*)&len, sizeof(len));
            std::string val(len, '\0');
            if (len > 0) in.read(&val[0], len);
            temp.push(val);
        }
        while (!temp.empty()) {
            push(temp.top());
            temp.pop();
        }
    }
}