#include "../include/queue.h"
#include <iostream>
#include <stdexcept>

namespace queue {
    Queue::Queue()  {}

    Queue::Queue(const Queue& other) : head(nullptr), tail(nullptr), count(0) {
        Node* curr = other.head;
        while (curr != nullptr) {
            push(curr->data);
            curr = curr->next;
        }
    }

    Queue& Queue::operator=(const Queue& other) {
        if (this != &other) {
            Queue temp(other);
            std::swap(head, temp.head);
            std::swap(tail, temp.tail);
            std::swap(count, temp.count);
        }
        return *this;
    }

    Queue::~Queue() {
        clear();
    }

    void Queue::clear() {
        while (head != nullptr) {
            Node* temp = head;
            head = head->next;
            delete temp;
        }
        tail = nullptr;
        count = 0;
    }

    void Queue::push(const std::string& value) {
        Node* new_node = new Node{value, nullptr};

        if (tail == nullptr) {
            head = tail = new_node;
        } else {
            tail->next = new_node;
            tail = new_node;
        }
        ++count;
    }

    void Queue::pop() {
        if (head == nullptr) {
            throw std::underflow_error("Cannot pop from empty queue");
        }

        Node* temp = head;
        head = head->next;

        if (head == nullptr) {
            tail = nullptr;
        }

        delete temp;
        --count;
    }

    std::string Queue::front() const {
        if (head == nullptr) {
            throw std::underflow_error("Queue is empty");
        }
        return head->data;
    }

    std::string Queue::back() const {
        if (tail == nullptr) {
            throw std::underflow_error("Queue is empty");
        }
        return tail->data;
    }

    bool Queue::empty() const {
        return head == nullptr;
    }

    size_t Queue::size() const {
        return count;
    }

    void Queue::print() const {
        std::cout << "Queue: [ ";
        Node* curr = head;
        while (curr != nullptr) {
            std::cout << "\"" << curr->data << "\" ";
            curr = curr->next;
        }
        std::cout << "]\n";
    }

    void Queue::saveText(const std::string& filename) const {
        std::ofstream out(filename);
        if (!out.is_open()) throw std::runtime_error("Cannot open file for writing");

        out << count << "\n";
        Node* curr = head;
        while (curr != nullptr) {
            out << std::quoted(curr->data) << "\n";
            curr = curr->next;
        }
    }

    void Queue::loadText(const std::string& filename) {
        std::ifstream in(filename);
        if (!in.is_open()) throw std::runtime_error("Cannot open file for reading");

        clear();
        size_t total = 0;
        in >> total;

        std::string val;
        for (size_t i = 0; i < total; ++i) {
            if (in >> std::quoted(val)) {
                push(val);
            }
        }
    }

    void Queue::saveBinary(const std::string& filename) const {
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

    void Queue::loadBinary(const std::string& filename) {
        std::ifstream in(filename, std::ios::binary);
        if (!in.is_open()) throw std::runtime_error("Cannot open binary file for reading");

        clear();
        uint64_t total = 0;
        in.read((char*)&total, sizeof(total));

        for (uint64_t i = 0; i < total; ++i) {
            uint64_t len = 0;
            in.read((char*)&len, sizeof(len));
            std::string val(len, '\0');
            if (len > 0) in.read(&val[0], len);
            push(val);
        }
    }

}