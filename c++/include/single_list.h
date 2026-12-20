#ifndef SINGLY_LINKED_LIST_H
#define SINGLY_LINKED_LIST_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

namespace singly {
    class SinglyLinkedList {
    public:
        struct Node {
            std::string data;
            Node* next;
        };

    private:
        Node* head{nullptr};
        size_t count{0};

        void clear();

    public:
        SinglyLinkedList();
        SinglyLinkedList(const SinglyLinkedList& other);
        SinglyLinkedList& operator=(const SinglyLinkedList& other);
        ~SinglyLinkedList();

        void push_front(const std::string& value);
        void push_back(const std::string& value);
        void insert_after(Node* target, const std::string& value);
        void insert_before(Node* target, const std::string& value);

        void pop_front();
        void pop_back();
        void remove_after(Node* target);
        void remove_before(Node* target);

        [[nodiscard]] Node* find_by_value(const std::string& value) const;
        bool remove_by_value(const std::string& value);

        [[nodiscard]] std::string get_front() const;
        [[nodiscard]] std::string get_back() const;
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