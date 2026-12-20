#ifndef ARRAY_H
#define ARRAY_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

class Array {
private:
    std::string* data;
    size_t size{0};
    size_t capacity;

public:
    explicit Array(size_t fixed_capacity);
    Array(const Array& other);
    Array& operator=(const Array& other);
    ~Array();

    void push_back(const std::string& value);
    [[nodiscard]] std::string get(size_t index) const;
    void insert_at(size_t index, const std::string& value);
    void remove_at(size_t index);
    void replace(size_t index, const std::string& value);
    [[nodiscard]] size_t length() const;
    [[nodiscard]] size_t max_capacity() const;
    [[nodiscard]] bool empty() const;
    void print() const;
    void saveText(const std::string& filename) const;
    void loadText(const std::string& filename);
    void saveBinary(const std::string& filename) const;
    void loadBinary(const std::string& filename);
};

#endif