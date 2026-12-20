#include "../include/list.h"
#include <iostream>
#include <stdexcept>

namespace doubly {
    DoublyLinkedList::DoublyLinkedList()  {}

    DoublyLinkedList::DoublyLinkedList(const DoublyLinkedList& other)
        : head(nullptr), tail(nullptr), count(0) {
        Node* curr = other.head;
        while (curr != nullptr) {
            push_back(curr->data);
            curr = curr->next;
        }
    }

    DoublyLinkedList& DoublyLinkedList::operator=(const DoublyLinkedList& other) {
        if (this != &other) {
            DoublyLinkedList temp(other);
            std::swap(head, temp.head);
            std::swap(tail, temp.tail);
            std::swap(count, temp.count);
        }
        return *this;
    }

    DoublyLinkedList::~DoublyLinkedList() {
        clear();
    }

    void DoublyLinkedList::clear() {
        while (head != nullptr) {
            Node* temp = head;
            head = head->next;
            delete temp;
        }
        tail = nullptr;
        count = 0;
    }

    void DoublyLinkedList::push_front(const std::string& value) {
        Node* new_node = new Node{value, head, nullptr};
        if (head != nullptr) {
            head->prev = new_node;
        } else {
            tail = new_node;
        }
        head = new_node;
        ++count;
    }

    void DoublyLinkedList::push_back(const std::string& value) {
        Node* new_node = new Node{value, nullptr, tail};
        if (tail != nullptr) {
            tail->next = new_node;
        } else {
            head = new_node;
        }
        tail = new_node;
        ++count;
    }

    void DoublyLinkedList::insert_after(Node* target, const std::string& value) {
        if (target == nullptr) { return;
}

        if (target == tail) {
            push_back(value);
            return;
        }

        Node* new_node = new Node{value, target->next, target};
        target->next->prev = new_node;
        target->next = new_node;
        ++count;
    }

    void DoublyLinkedList::insert_before(Node* target, const std::string& value) {
        if (target == nullptr) { return;
}

        if (target == head) {
            push_front(value);
            return;
        }

        Node* new_node = new Node{value, target, target->prev};
        target->prev->next = new_node;
        target->prev = new_node;
        ++count;
    }

    void DoublyLinkedList::pop_front() {
        if (head == nullptr) { return;
}

        Node* temp = head;
        head = head->next;

        if (head != nullptr) {
            head->prev = nullptr;
        } else {
            tail = nullptr;
        }

        delete temp;
        --count;
    }

    void DoublyLinkedList::pop_back() {
        if (tail == nullptr) { return;
}

        Node* temp = tail;
        tail = tail->prev;

        if (tail != nullptr) {
            tail->next = nullptr;
        } else {
            head = nullptr;
        }

        delete temp;
        --count;
    }

    void DoublyLinkedList::remove_after(Node* target) {
        if (target == nullptr || target->next == nullptr) { return;
}

        Node* temp = target->next;
        target->next = temp->next;

        if (temp->next != nullptr) {
            temp->next->prev = target;
        } else {
            tail = target;
        }

        delete temp;
        --count;
    }

    void DoublyLinkedList::remove_before(Node* target) {
        if (target == nullptr || target->prev == nullptr) { return;
}

        Node* temp = target->prev;
        target->prev = temp->prev;

        if (temp->prev != nullptr) {
            temp->prev->next = target;
        } else {
            head = target;
        }

        delete temp;
        --count;
    }

    DoublyLinkedList::Node* DoublyLinkedList::find(const std::string& value) const {
        Node* curr = head;
        while (curr != nullptr) {
            if (curr->data == value) {
                return curr;
            }
            curr = curr->next;
        }
        return nullptr;
    }

    bool DoublyLinkedList::remove_by_value(const std::string& value) {
        Node* target = find(value);
        if (target == nullptr) { return false;
}

        if (target == head) {
            pop_front();
        } else if (target == tail) {
            pop_back();
        } else {
            target->prev->next = target->next;
            target->next->prev = target->prev;
            delete target;
            --count;
        }
        return true;
    }

    std::string DoublyLinkedList::get_front() const {
        if (head == nullptr) { throw std::underflow_error("List is empty");
}
        return head->data;
    }

    std::string DoublyLinkedList::get_back() const {
        if (tail == nullptr) { throw std::underflow_error("List is empty");
}
        return tail->data;
    }

    bool DoublyLinkedList::empty() const {
        return head == nullptr;
    }

    size_t DoublyLinkedList::size() const {
        return count;
    }

    void DoublyLinkedList::print_forward() const {
        std::cout << "List (forward): [ ";
        Node* curr = head;
        while (curr != nullptr) {
            std::cout << "\"" << curr->data << "\" ";
            curr = curr->next;
        }
        std::cout << "]\n";
    }

    void DoublyLinkedList::print_backward() const {
        std::cout << "List (backward): [ ";
        Node* curr = tail;
        while (curr != nullptr) {
            std::cout << "\"" << curr->data << "\" ";
            curr = curr->prev;
        }
        std::cout << "]\n";
    }

    void DoublyLinkedList::saveText(const std::string& filename) const {
        std::ofstream out(filename);
        if (!out.is_open()) throw std::runtime_error("Cannot open file for writing");

        out << count << "\n";
        Node* curr = head;
        while (curr != nullptr) {
            out << std::quoted(curr->data) << "\n";
            curr = curr->next;
        }
    }

    void DoublyLinkedList::loadText(const std::string& filename) {
        std::ifstream in(filename);
        if (!in.is_open()) throw std::runtime_error("Cannot open file for reading");

        clear();
        size_t total = 0;
        in >> total;

        std::string val;
        for (size_t i = 0; i < total; ++i) {
            if (in >> std::quoted(val)) {
                push_back(val);
            }
        }
    }

    void DoublyLinkedList::saveBinary(const std::string& filename) const {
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

    void DoublyLinkedList::loadBinary(const std::string& filename) {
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
            push_back(val);
        }
    }
}