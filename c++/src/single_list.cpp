#include "../include/single_list.h"
#include <iostream>
#include <stdexcept>

namespace singly {
    SinglyLinkedList::SinglyLinkedList()  {}

    SinglyLinkedList::SinglyLinkedList(const SinglyLinkedList& other) : head(nullptr), count(0) {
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

    SinglyLinkedList& SinglyLinkedList::operator=(const SinglyLinkedList& other) {
        if (this != &other) {
            SinglyLinkedList temp(other);
            std::swap(head, temp.head);
            std::swap(count, temp.count);
        }
        return *this;
    }

    SinglyLinkedList::~SinglyLinkedList() {
        clear();
    }

    void SinglyLinkedList::clear() {
        while (head != nullptr) {
            Node* temp = head;
            head = head->next;
            delete temp;
        }
        count = 0;
    }

    void SinglyLinkedList::push_front(const std::string& value) {
        Node* new_node = new Node{value, head};
        head = new_node;
        ++count;
    }

    void SinglyLinkedList::push_back(const std::string& value) {
        Node* new_node = new Node{value, nullptr};
        if (head == nullptr) {
            head = new_node;
            ++count;
            return;
        }
        Node* curr = head;
        while (curr->next != nullptr) {
            curr = curr->next;
        }
        curr->next = new_node;
        ++count;
    }

    void SinglyLinkedList::insert_after(Node* target, const std::string& value) {
        if (target == nullptr) { return;
}
        Node* new_node = new Node{value, target->next};
        target->next = new_node;
        ++count;
    }

    void SinglyLinkedList::insert_before(Node* target, const std::string& value) {
        if (target == nullptr || head == nullptr) { return;
}

        if (head == target) {
            push_front(value);
            return;
        }

        Node* curr = head;
        while (curr->next != nullptr && curr->next != target) {
            curr = curr->next;
        }

        if (curr->next == target) {
            Node* new_node = new Node{value, target};
            curr->next = new_node;
            ++count;
        }
    }

    void SinglyLinkedList::pop_front() {
        if (head == nullptr) { return;
}
        Node* temp = head;
        head = head->next;
        delete temp;
        --count;
    }

    void SinglyLinkedList::pop_back() {
        if (head == nullptr) { return;
}

        if (head->next == nullptr) {
            delete head;
            head = nullptr;
            --count;
            return;
        }

        Node* curr = head;
        while (curr->next->next != nullptr) {
            curr = curr->next;
        }
        delete curr->next;
        curr->next = nullptr;
        --count;
    }

    void SinglyLinkedList::remove_after(Node* target) {
        if (target == nullptr || target->next == nullptr) { return;
}
        Node* temp = target->next;
        target->next = temp->next;
        delete temp;
        --count;
    }

    void SinglyLinkedList::remove_before(Node* target) {
        if (target == nullptr || head == nullptr || head == target) { return;
}

        if (head->next == target) {
            pop_front();
            return;
        }

        Node* curr = head;
        while (curr->next != nullptr && curr->next->next != target) {
            curr = curr->next;
        }

        if (curr->next != nullptr && curr->next->next == target) {
            Node* temp = curr->next;
            curr->next = target;
            delete temp;
            --count;
        }
    }

    SinglyLinkedList::Node* SinglyLinkedList::find_by_value(const std::string& value) const {
        Node* curr = head;
        while (curr != nullptr) {
            if (curr->data == value) {
                return curr;
            }
            curr = curr->next;
        }
        return nullptr;
    }

    bool SinglyLinkedList::remove_by_value(const std::string& value) {
        if (head == nullptr) { return false;
}

        if (head->data == value) {
            pop_front();
            return true;
        }

        Node* curr = head;
        while (curr->next != nullptr && curr->next->data != value) {
            curr = curr->next;
        }

        if (curr->next != nullptr) {
            Node* temp = curr->next;
            curr->next = temp->next;
            delete temp;
            --count;
            return true;
        }
        return false;
    }

    std::string SinglyLinkedList::get_front() const {
        if (head == nullptr) { throw std::underflow_error("List is empty");
}
        return head->data;
    }

    std::string SinglyLinkedList::get_back() const {
        if (head == nullptr) { throw std::underflow_error("List is empty");
}
        Node* curr = head;
        while (curr->next != nullptr) {
            curr = curr->next;
        }
        return curr->data;
    }

    bool SinglyLinkedList::empty() const {
        return head == nullptr;
    }

    size_t SinglyLinkedList::size() const {
        return count;
    }

    void SinglyLinkedList::print() const {
        std::cout << "List: [ ";
        Node* curr = head;
        while (curr != nullptr) {
            std::cout << "\"" << curr->data << "\" ";
            curr = curr->next;
        }
        std::cout << "]\n";
    }

    void SinglyLinkedList::saveText(const std::string& filename) const {
        std::ofstream out(filename);
        if (!out.is_open()) throw std::runtime_error("Cannot open file for writing");

        out << count << "\n";
        Node* curr = head;
        while (curr != nullptr) {
            out << std::quoted(curr->data) << "\n";
            curr = curr->next;
        }
    }

    void SinglyLinkedList::loadText(const std::string& filename) {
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

    void SinglyLinkedList::saveBinary(const std::string& filename) const {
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

    void SinglyLinkedList::loadBinary(const std::string& filename) {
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