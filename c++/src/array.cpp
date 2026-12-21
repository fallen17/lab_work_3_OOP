#include "../include/array.h"
#include <iostream>
#include <stdexcept>

Array::Array(size_t fixed_capacity)
    : data(new std::string[fixed_capacity]),  capacity(fixed_capacity) {}

Array::Array(const Array& other)
    : data(new std::string[other.capacity]), size(other.size), capacity(other.capacity) {
    for (size_t i = 0; i < size; ++i) {
        data[i] = other.data[i];
    }
}

Array& Array::operator=(const Array& other) {
    if (this != &other) {
        Array temp(other);
        std::swap(data, temp.data);
        std::swap(size, temp.size);
        std::swap(capacity, temp.capacity);
    }
    return *this;
}

Array::~Array() {
    delete[] data;
}

void Array::push_back(const std::string& value) {
    if (size >= capacity) {
        throw std::overflow_error("Array overflow: cannot add to full array");
    }
    data[size++] = value;
}

std::string Array::get(size_t index) const {
    if (index >= size) {
        throw std::out_of_range("Index out of range");
    }
    return data[index];
}

void Array::insert_at(size_t index, const std::string& value) {
    if (index > size) {
        throw std::out_of_range("Index out of range");
    }
    if (size >= capacity) {
        throw std::overflow_error("Array overflow: cannot insert into full array");
    }

    for (size_t i = size; i > index; --i) {
        data[i] = data[i - 1];
    }

    data[index] = value;
    ++size;
}

void Array::remove_at(size_t index) {
    if (index >= size) {
        throw std::out_of_range("Index out of range");
    }
    for (size_t i = index; i + 1 < size; ++i) {
        data[i] = data[i + 1];
    }

    data[size - 1].clear();
    --size;
}

void Array::replace(size_t index, const std::string& value) {
    if (index >= size) {
        throw std::out_of_range("Index out of range");
    }
    data[index] = value;
}

size_t Array::length() const {
    return size;
}

size_t Array::max_capacity() const {
    return capacity;
}

bool Array::empty() const {
    return size == 0;
}

void Array::print() const {
    std::cout << "[";
    for (size_t i = 0; i < size; ++i) {
        std::cout << "\"" << data[i] << "\"" << (i + 1 < size ? ", " : " ");
    }
    std::cout << "] (size: " << size << ", max_capacity: " << capacity << ")\n";
}

void Array::saveText(const std::string& filename) const {
    std::ofstream out(filename);
    if (!out.is_open()) { throw std::runtime_error("Cannot open file for writing");
}

    out << capacity << " " << size << "\n";
    for (size_t i = 0; i < size; ++i) {
        out << std::quoted(data[i]) << "\n";
    }
}

void Array::loadText(const std::string& filename) {
    std::ifstream in(filename);
    if (!in.is_open()) { throw std::runtime_error("Cannot open file for reading");
}

    size_t new_cap = 0;
    size_t new_size = 0;
    in >> new_cap >> new_size;

    delete[] data;
    capacity = new_cap;
    size = 0;
    data = new std::string[capacity];

    std::string val;
    for (size_t i = 0; i < new_size; ++i) {
        if (in >> std::quoted(val)) {
            push_back(val);
        }
    }
}

void Array::saveBinary(const std::string& filename) const {
    std::ofstream out(filename, std::ios::binary);
    if (!out.is_open()) { throw std::runtime_error("Cannot open binary file for writing");
}

    auto cap64 = (uint64_t)capacity;
    auto size64 = (uint64_t)size;
    out.write((const char*)&cap64, sizeof(cap64));
    out.write((const char*)&size64, sizeof(size64));

    for (size_t i = 0; i < size; ++i) {
        auto len = (uint64_t)data[i].size();
        out.write((const char*)&len, sizeof(len));
        out.write(data[i].data(), len);
    }
}

void Array::loadBinary(const std::string& filename) {
    std::ifstream in(filename, std::ios::binary);
    if (!in.is_open()) { throw std::runtime_error("Cannot open binary file for reading");
}

    uint64_t cap64 = 0;
    uint64_t size64 = 0;
    in.read((char*)&cap64, sizeof(cap64));
    in.read((char*)&size64, sizeof(size64));

    delete[] data;
    capacity = (size_t)cap64;
    size = 0;
    data = new std::string[capacity];

    for (uint64_t i = 0; i < size64; ++i) {
        uint64_t len = 0;
        in.read((char*)&len, sizeof(len));
        std::string val(len, '\0');
        if (len > 0) { in.read(val.data(), len);
}
        push_back(val);
    }
}
