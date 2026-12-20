#ifndef DOUBLY_LINKED_LIST_H
#define DOUBLY_LINKED_LIST_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

namespace doubly {
    class DoublyLinkedList {
    public:
        struct Node {
            std::string data;
            Node* next;
            Node* prev;
        };

    private:
        Node* head{nullptr};
        Node* tail{nullptr};
        size_t count{0};

        void clear();

    public:
        DoublyLinkedList();
        DoublyLinkedList(const DoublyLinkedList& other);
        DoublyLinkedList& operator=(const DoublyLinkedList& other);
        ~DoublyLinkedList();

        void push_front(const std::string& value);
        void push_back(const std::string& value);
        void insert_after(Node* target, const std::string& value);
        void insert_before(Node* target, const std::string& value);

        void pop_front();
        void pop_back();
        void remove_after(Node* target);
        void remove_before(Node* target);

        [[nodiscard]] Node* find(const std::string& value) const;
        bool remove_by_value(const std::string& value);

        [[nodiscard]] std::string get_front() const;
        [[nodiscard]] std::string get_back() const;
        [[nodiscard]] bool empty() const;
        [[nodiscard]] size_t size() const;
        void print_forward() const;
        void print_backward() const;

        void saveText(const std::string& filename) const;
        void loadText(const std::string& filename);
        void saveBinary(const std::string& filename) const;
        void loadBinary(const std::string& filename);
    };
}

#endif