#ifndef AVL_H
#define AVL_H

#include <string>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iomanip>

namespace AVL {
    class AVLTree {
    private:
        struct Node {
            int value;
            int height{1};
            Node* left{nullptr};
            Node* right{nullptr};

            explicit Node(int val)
                : value(val) {}
        };

        Node* root{nullptr};
        size_t count{0};

        static int getHeight(Node* node) ;
        static int getBalance(Node* node) ;
        static void updateHeight(Node* node);
        static Node* findMin(Node* node) ;

        Node* rotateLeft(Node* x);
        Node* rotateRight(Node* y);
        Node* balance(Node* node);

        Node* insert(Node* node, int value, bool& inserted);
        Node* search(Node* node, int value) const;
        Node* remove(Node* node, int value, bool& removed);
        void print(Node* node, const std::string& prefix, bool isLeft) const;

        void clear(Node* node);
        Node* copyTree(Node* node) const;

        void saveTextNode(Node* node, std::ofstream& out) const;
        void saveBinaryNode(Node* node, std::ofstream& out) const;

    public:
        AVLTree();
        AVLTree(const AVLTree& other);
        AVLTree& operator=(const AVLTree& other);
        ~AVLTree();

        void insert(int value);
        [[nodiscard]] bool search(int value) const;
        bool remove(int value);
        [[nodiscard]] int min() const;
        [[nodiscard]] int height() const;
        [[nodiscard]] bool empty() const;
        [[nodiscard]] size_t size() const;
        void clear();
        void print() const;
        void saveText(const std::string& filename) const;
        void loadText(const std::string& filename);
        void saveBinary(const std::string& filename) const;
        void loadBinary(const std::string& filename);
    };
}

#endif