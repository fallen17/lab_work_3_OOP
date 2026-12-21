#include "../include/hash_chaining.h"
#include <iostream>
#include <string>
#include <utility>

Node::Node(std::string  k, std::string  v)
    : key(std::move(k)), value(std::move(v)) {}

HashTableChaining::HashTableChaining(int cap)
    : capacity(cap) {
    buckets = new Node*[capacity];
    for (int i = 0; i < capacity; ++i) {
        buckets[i] = nullptr;
    }
}

HashTableChaining::~HashTableChaining() {
    for (int i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
    }
    delete[] buckets;
}

int HashTableChaining::hash(const std::string& key) const {
    unsigned int sum = 0;
    int len = (int)key.length();

    for (int i = 0; i < len; i += 3) {
        unsigned int part = 0;
        for (int j = 0; j < 3 && (i + j) < len; ++j) {
            part = part * 256 + (unsigned char)key[i + j];
        }
        sum += part;
    }

    return (int)(sum % (unsigned int)capacity);
}

std::string HashTableChaining::find(const std::string& key) const {
    int index = hash(key);
    Node* curr = buckets[index];

    while (curr != nullptr) {
        if (curr->key == key) {
            return curr->value;
        }
        curr = curr->next;
    }

    return "";
}

void HashTableChaining::insert(const std::string& key, const std::string& value) {
    int index = hash(key);
    Node* curr = buckets[index];

    while (curr != nullptr) {
        if (curr->key == key) {
            curr->value = value;
            return;
        }
        curr = curr->next;
    }

    Node* newNode = new Node(key, value);
    newNode->next = buckets[index];
    buckets[index] = newNode;
}

bool HashTableChaining::remove(const std::string& key) {
    int index = hash(key);
    Node* curr = buckets[index];
    Node* prev = nullptr;

    while (curr != nullptr) {
        if (curr->key == key) {
            if (prev == nullptr) {
                buckets[index] = curr->next;
            } else {
                prev->next = curr->next;
            }
            delete curr;
            return true;
        }
        prev = curr;
        curr = curr->next;
    }

    return false;
}

void HashTableChaining::debugPrint() const {
    std::cout << "\n\tСостояние таблицы (метод цепочек)\n";
    for (int i = 0; i < capacity; ++i) {
        std::cout << "[" << i << "] : ";
        Node* curr = buckets[i];
        while (curr != nullptr) {
            std::cout << curr->key << ":" << curr->value << " -> ";
            curr = curr->next;
        }
        std::cout << "nullptr\n";
    }
    std::cout << "...\n";
}


void HashTableChaining::saveText(const std::string& filename) const {
    std::ofstream out(filename);
    if (!out.is_open()) { throw std::runtime_error("Cannot open file for writing");
}

    int total = 0;
    for (int i = 0; i < capacity; ++i) {
        for (Node* curr = buckets[i]; curr != nullptr; curr = curr->next) {
            ++total;
        }
    }

    out << capacity << " " << total << "\n";
    for (int i = 0; i < capacity; ++i) {
        for (Node* curr = buckets[i]; curr != nullptr; curr = curr->next) {
            out << std::quoted(curr->key) << " " << std::quoted(curr->value) << "\n";
        }
    }
}

void HashTableChaining::loadText(const std::string& filename) {
    std::ifstream in(filename);
    if (!in.is_open()) { throw std::runtime_error("Cannot open file for reading");
}

    for (int i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
    }
    delete[] buckets;

    int new_cap = 0;
    int total = 0;
    in >> new_cap >> total;

    capacity = new_cap;
    buckets = new Node*[capacity];
    for (int i = 0; i < capacity; ++i) { buckets[i] = nullptr;
}

    std::string k;
    std::string v;
    for (int i = 0; i < total; ++i) {
        if (in >> std::quoted(k) >> std::quoted(v)) {
            insert(k, v);
        }
    }
}

void HashTableChaining::saveBinary(const std::string& filename) const {
    std::ofstream out(filename, std::ios::binary);
    if (!out.is_open()) { throw std::runtime_error("Cannot open binary file for writing");
}

    uint64_t total = 0;
    for (int i = 0; i < capacity; ++i) {
        for (Node* curr = buckets[i]; curr != nullptr; curr = curr->next) {
            ++total;
        }
    }

    int cap = capacity;
    out.write((const char*)&cap, sizeof(cap));
    out.write((const char*)&total, sizeof(total));

    for (int i = 0; i < capacity; ++i) {
        for (Node* curr = buckets[i]; curr != nullptr; curr = curr->next) {
            auto klen = (uint64_t)curr->key.size();
            auto vlen = (uint64_t)curr->value.size();
            out.write((const char*)&klen, sizeof(klen));
            out.write(curr->key.data(), klen);
            out.write((const char*)&vlen, sizeof(vlen));
            out.write(curr->value.data(), vlen);
        }
    }
}

void HashTableChaining::loadBinary(const std::string& filename) {
    std::ifstream in(filename, std::ios::binary);
    if (!in.is_open()) { throw std::runtime_error("Cannot open binary file for reading");
}

    for (int i = 0; i < capacity; ++i) {
        Node* curr = buckets[i];
        while (curr != nullptr) {
            Node* temp = curr;
            curr = curr->next;
            delete temp;
        }
    }
    delete[] buckets;

    int new_cap = 0;
    uint64_t total = 0;
    in.read((char*)&new_cap, sizeof(new_cap));
    in.read((char*)&total, sizeof(total));

    capacity = new_cap;
    buckets = new Node*[capacity];
    for (int i = 0; i < capacity; ++i) { buckets[i] = nullptr;
}

    for (uint64_t i = 0; i < total; ++i) {
        uint64_t klen = 0;
        uint64_t vlen = 0;
        in.read((char*)&klen, sizeof(klen));
        std::string k(klen, '\0');
        if (klen > 0) { in.read(k.data(), klen);
}

        in.read((char*)&vlen, sizeof(vlen));
        std::string v(vlen, '\0');
        if (vlen > 0) { in.read(v.data(), vlen);
}

        insert(k, v);
    }
}