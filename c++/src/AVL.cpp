#include "../include/AVL.h"
#include <algorithm>
#include <iostream>
#include <stdexcept>

namespace AVL {
    AVLTree::AVLTree()  = default;

    AVLTree::AVLTree(const AVLTree& other)
        : root(copyTree(other.root)), count(other.count) {}

    AVLTree& AVLTree::operator=(const AVLTree& other) {
        if (this != &other) {
            AVLTree temp(other);
            std::swap(root, temp.root);
            std::swap(count, temp.count);
        }
        return *this;
    }

    AVLTree::~AVLTree() {
        clear(root);
    }

    AVLTree::Node* AVLTree::copyTree(Node* node) const {
        if (node == nullptr) {
            return nullptr;
        }
        Node* new_node = new Node(node->value);
        new_node->height = node->height;
        new_node->left = copyTree(node->left);
        new_node->right = copyTree(node->right);
        return new_node;
    }

    void AVLTree::clear(Node* node) {
        if (node == nullptr) {
            return;
        }
        clear(node->left);
        clear(node->right);
        delete node;
    }

    int AVLTree::getHeight(Node* node) {
        return (node != nullptr) ? node->height : 0;
    }

    int AVLTree::getBalance(Node* node) {
        return (node != nullptr) ? getHeight(node->left) - getHeight(node->right) : 0;
    }

    void AVLTree::updateHeight(Node* node) {
        if (node != nullptr) {
            node->height = 1 + std::max(getHeight(node->left), getHeight(node->right));
        }
    }

    AVLTree::Node* AVLTree::findMin(Node* node) {
        while ((node != nullptr) && (node->left != nullptr)) {
            node = node->left;
        }
        return node;
    }

    AVLTree::Node* AVLTree::rotateLeft(Node* x) {
        Node* y = x->right;
        Node* T2 = y->left;

        y->left = x;
        x->right = T2;

        updateHeight(x);
        updateHeight(y);
        return y;
    }

    AVLTree::Node* AVLTree::rotateRight(Node* y) {
        Node* x = y->left;
        Node* T2 = x->right;

        x->right = y;
        y->left = T2;

        updateHeight(y);
        updateHeight(x);
        return x;
    }

    AVLTree::Node* AVLTree::balance(Node* node) {
        if (node == nullptr) { return node;
}

        updateHeight(node);
        int balanceFactor = getBalance(node);

        if (balanceFactor > 1 && getBalance(node->left) >= 0) {
            return rotateRight(node);
        }
        if (balanceFactor < -1 && getBalance(node->right) <= 0) {
            return rotateLeft(node);
        }
        if (balanceFactor > 1 && getBalance(node->left) < 0) {
            node->left = rotateLeft(node->left);
            return rotateRight(node);
        }
        if (balanceFactor < -1 && getBalance(node->right) > 0) {
            node->right = rotateRight(node->right);
            return rotateLeft(node);
        }

        return node;
    }

    AVLTree::Node* AVLTree::insert(Node* node, int value, bool& inserted) {
        if (node == nullptr) {
            inserted = true;
            return new Node(value);
        }

        if (value < node->value) {
            node->left = insert(node->left, value, inserted);
        } else if (value > node->value) {
            node->right = insert(node->right, value, inserted);
        } else {
            return node;
        }
        return balance(node);
    }

    AVLTree::Node* AVLTree::search(Node* node, int value) const {
        if ((node == nullptr) || node->value == value) {
            return node;
        }

        if (value < node->value) {
            return search(node->left, value);
        }
        return search(node->right, value);
    }

    AVLTree::Node* AVLTree::remove(Node* node, int value, bool& removed) {
        if (node == nullptr) { return nullptr;
}

        if (value < node->value) {
            node->left = remove(node->left, value, removed);
        } else if (value > node->value) {
            node->right = remove(node->right, value, removed);
        } else {
            removed = true;
            if ((node->left == nullptr) || (node->right == nullptr)) {
                Node* temp = (node->left != nullptr) ? node->left : node->right;

                if (temp == nullptr) {
                    temp = node;
                    node = nullptr;
                } else {
                    *node = *temp;
                }
                delete temp;
            } else {
                Node* temp = findMin(node->right);
                node->value = temp->value;
                bool dummy = false;
                node->right = remove(node->right, temp->value, dummy);
            }
        }

        if (node == nullptr) { return nullptr;
}
        return balance(node);
    }

    void AVLTree::print(Node* node, const std::string& prefix, bool isLeft) const {
        if (node == nullptr) {
            return;
        }

        std::cout << prefix;
        std::cout << (isLeft ? "├── " : "└── ");
        std::cout << node->value << " (h:" << node->height << ")\n";

        print(node->left, prefix + (isLeft ? "│   " : "    "), true);
        print(node->right, prefix + (isLeft ? "│   " : "    "), false);
    }

    void AVLTree::insert(int value) {
        bool inserted = false;
        root = insert(root, value, inserted);
        if (inserted) {
            ++count;
        }
    }

    bool AVLTree::search(int value) const {
        return search(root, value) != nullptr;
    }

    bool AVLTree::remove(int value) {
        bool removed = false;
        root = remove(root, value, removed);
        if (removed) {
            --count;
        }
        return removed;
    }

    int AVLTree::min() const {
        if (root == nullptr) {
            throw std::underflow_error("AVL tree is empty");
        }
        return findMin(root)->value;
    }

    int AVLTree::height() const {
        return getHeight(root);
    }

    bool AVLTree::empty() const {
        return root == nullptr;
    }

    size_t AVLTree::size() const {
        return count;
    }

    void AVLTree::clear() {
        clear(root);
        root = nullptr;
        count = 0;
    }

    void AVLTree::print() const {
        print(root, "", true);
    }

    void AVLTree::saveTextNode(Node* node, std::ofstream& out) const {
        if (node == nullptr) { return;
}
        out << node->value << " ";
        saveTextNode(node->left, out);
        saveTextNode(node->right, out);
    }

    void AVLTree::saveText(const std::string& filename) const {
        std::ofstream out(filename);
        if (!out.is_open()) { throw std::runtime_error("Cannot open file for writing");
}

        out << count << "\n";
        saveTextNode(root, out);
        out << "\n";
    }

    void AVLTree::loadText(const std::string& filename) {
        std::ifstream in(filename);
        if (!in.is_open()) { throw std::runtime_error("Cannot open file for reading");
}

        clear();
        size_t total = 0;
        in >> total;

        int val = 0;
        for (size_t i = 0; i < total; ++i) {
            if (in >> val) {
                insert(val);
            }
        }
    }

    void AVLTree::saveBinaryNode(Node* node, std::ofstream& out) const {
        if (node == nullptr) { return;
}
        int val = node->value;
        out.write((const char*)&val, sizeof(val));
        saveBinaryNode(node->left, out);
        saveBinaryNode(node->right, out);
    }

    void AVLTree::saveBinary(const std::string& filename) const {
        std::ofstream out(filename, std::ios::binary);
        if (!out.is_open()) { throw std::runtime_error("Cannot open binary file for writing");
}

        auto total = (uint64_t)count;
        out.write((const char*)&total, sizeof(total));
        saveBinaryNode(root, out);
    }

    void AVLTree::loadBinary(const std::string& filename) {
        std::ifstream in(filename, std::ios::binary);
        if (!in.is_open()) { throw std::runtime_error("Cannot open binary file for reading");
}

        clear();
        uint64_t total = 0;
        in.read((char*)&total, sizeof(total));

        for (uint64_t i = 0; i < total; ++i) {
            int val = 0;
            in.read((char*)&val, sizeof(val));
            insert(val);
        }
    }
}