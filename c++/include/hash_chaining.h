#ifndef HASH_CHAINING_H
#define HASH_CHAINING_H

#include <string>
#include <cstdint>
#include <fstream>
#include <iomanip>

struct Node {
    std::string key;
    std::string value;
    Node* next{nullptr};

    Node(std::string  k, std::string  v);
};

class HashTableChaining {
private:
    Node** buckets;
    int capacity;

    [[nodiscard]] int hash(const std::string& key) const;

public:
    HashTableChaining(int cap);
    ~HashTableChaining();

    [[nodiscard]] std::string find(const std::string& key) const;
    void insert(const std::string& key, const std::string& value);
    bool remove(const std::string& key);
    void debugPrint() const;
    void saveText(const std::string& filename) const;
    void loadText(const std::string& filename);
    void saveBinary(const std::string& filename) const;
    void loadBinary(const std::string& filename);
};

#endif