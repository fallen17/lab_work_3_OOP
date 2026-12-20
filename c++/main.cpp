#include <iostream>
#include <fstream>
#include <sstream>
#include <string>
#include <filesystem>
#include <exception>
#include <system_error>

#include "include/array.h"
#include "include/AVL.h"
#include "include/list.h"
#include "include/hash_chaining.h"
#include "include/queue.h"
#include "include/single_list.h"
#include "include/stack.h"

using namespace std;

Array currentArray(100);
singly::SinglyLinkedList singlyList;
doubly::DoublyLinkedList doublyList;
queue::Queue currentQueue;
stack::Stack currentStack;
AVL::AVLTree currentAVL;
HashTableChaining* currentHash = new HashTableChaining(100);

struct Query {
    string command;
    string name;
    int number = 0;
    string value = "";
    string value2 = "";
};

bool isBinaryFile(const string& filename) {
    if (filename.size() < 4) return false;
    return filename.substr(filename.size() - 4) == ".bin";
}

bool parseArguments(int argc, char* argv[], string& filename, string& text) {
    if (argc != 5) return false;
    if (string(argv[1]) != "--file" || string(argv[3]) != "--query") return false;
    filename = argv[2];
    text = argv[4];
    return !filename.empty() && !text.empty();
}

int argumentCount(const string& command) {
    if (command.empty()) return -1;
    char type = command[0];
    string operation = command.substr(1);

    if (operation == "INIT") return 0;
    if (operation == "SAVE_TXT" || operation == "LOAD_TXT" ||
        operation == "SAVE_BIN" || operation == "LOAD_BIN") return 1;

    if (type == 'M') {
        if (operation == "PUSH" || operation == "GET" || operation == "REMOVE") return 1;
        if (operation == "SET" || operation == "REPLACE" || operation == "INSERT") return 2;
        if (operation == "LENGTH" || operation == "PRINT") return 0;
    } else if (type == 'F' || type == 'L') {
        if (operation == "PUSH_FRONT" || operation == "PUSH_BACK" || operation == "FIND" ||
            operation == "REMOVE" || operation == "REMOVE_AFTER" || operation == "REMOVE_BEFORE") return 1;
        if (operation == "INSERT_AFTER" || operation == "INSERT_BEFORE") return 2;
        if (operation == "POP_FRONT" || operation == "POP_BACK" || operation == "PRINT" ||
            operation == "PRINT_F" || operation == "PRINT_B" ||
            operation == "GET_FRONT" || operation == "GET_BACK") return 0;
    } else if (type == 'Q' || type == 'S') {
        if (operation == "PUSH") return 1;
        if (operation == "POP" || operation == "PRINT") return 0;
    } else if (type == 'A') {
        if (operation == "INSERT" || operation == "REMOVE" || operation == "FIND") return 1;
        if (operation == "PRINT") return 0;
    } else if (type == 'H') {
        if (operation == "INSERT") return 2;
        if (operation == "FIND" || operation == "REMOVE") return 1;
        if (operation == "PRINT") return 0;
    }
    return -1;
}

bool firstArgumentIsNumber(const string& command) {
    if (command.empty()) return false;
    return command == "MGET" || command == "MSET" || command == "MREPLACE" ||
           command == "MINSERT" || command == "MREMOVE" ||
           command == "AINSERT" || command == "AREMOVE" || command == "AFIND";
}

bool parseQuery(const string& text, Query& query) {
    query = Query{};
    istringstream input(text);
    if (!(input >> query.command >> query.name)) return false;
    int count = argumentCount(query.command);
    if (count == -1) return false;

    if (count >= 1) {
        string token;
        if (!(input >> token)) return false;
        if (firstArgumentIsNumber(query.command)) {
            istringstream valStream(token);
            if (!(valStream >> query.number)) return false;
        } else {
            query.value = token;
        }
    }
    if (count == 2) {
        if (firstArgumentIsNumber(query.command)) {
            if (!(input >> query.value)) return false;
        } else {
            if (!(input >> query.value2)) return false;
        }
    }
    string extra;
    return !(input >> extra);
}

bool canCreate(const string& command) {
    return command.find("PUSH") != string::npos ||
           command.find("INIT") != string::npos ||
           command.find("INSERT") != string::npos ||
           command.find("LOAD_") != string::npos;
}

void resetStructure(char type) {
    switch (type) {
        case 'M': currentArray = Array(100); break;
        case 'F': singlyList = singly::SinglyLinkedList(); break;
        case 'L': doublyList = doubly::DoublyLinkedList(); break;
        case 'Q': currentQueue = queue::Queue(); break;
        case 'S': currentStack = stack::Stack(); break;
        case 'A': currentAVL.clear(); break;
        case 'H':
            delete currentHash;
            currentHash = new HashTableChaining(100);
            break;
        default: break;
    }
}

bool loadFromFile(char type, const string& filename, bool binary) {
    error_code error;
    if (!filesystem::exists(filename, error) || error) {
        return false;
    }

    try {
        switch (type) {
            case 'M': binary ? currentArray.loadBinary(filename) : currentArray.loadText(filename); break;
            case 'F': binary ? singlyList.loadBinary(filename) : singlyList.loadText(filename); break;
            case 'L': binary ? doublyList.loadBinary(filename) : doublyList.loadText(filename); break;
            case 'Q': binary ? currentQueue.loadBinary(filename) : currentQueue.loadText(filename); break;
            case 'S': binary ? currentStack.loadBinary(filename) : currentStack.loadText(filename); break;
            case 'A': binary ? currentAVL.loadBinary(filename) : currentAVL.loadText(filename); break;
            case 'H': binary ? currentHash->loadBinary(filename) : currentHash->loadText(filename); break;
            default: return false;
        }
    } catch (const exception& e) {
        cerr << "Ошибка загрузки: " << e.what() << "\n";
        return false;
    }
    return true;
}

bool saveToFile(char type, const string& filename, bool binary) {
    try {
        switch (type) {
            case 'M': binary ? currentArray.saveBinary(filename) : currentArray.saveText(filename); break;
            case 'F': binary ? singlyList.saveBinary(filename) : singlyList.saveText(filename); break;
            case 'L': binary ? doublyList.saveBinary(filename) : doublyList.saveText(filename); break;
            case 'Q': binary ? currentQueue.saveBinary(filename) : currentQueue.saveText(filename); break;
            case 'S': binary ? currentStack.saveBinary(filename) : currentStack.saveText(filename); break;
            case 'A': binary ? currentAVL.saveBinary(filename) : currentAVL.saveText(filename); break;
            case 'H': binary ? currentHash->saveBinary(filename) : currentHash->saveText(filename); break;
            default: return false;
        }
    } catch (const exception& e) {
        cerr << "Ошибка сохранения: " << e.what() << "\n";
        return false;
    }
    return true;
}

bool executeCommand(char type, const Query& query, bool& changed) {
    changed = false;
    const string& cmd = query.command;
    string op = cmd.substr(1);

    try {
        // Явные команды сериализации / десериализации в отдельный файл
        if (op == "SAVE_TXT") {
            return saveToFile(type, query.value, false);
        }
        if (op == "SAVE_BIN") {
            return saveToFile(type, query.value, true);
        }
        if (op == "LOAD_TXT") {
            bool ok = loadFromFile(type, query.value, false);
            changed = ok;
            return ok;
        }
        if (op == "LOAD_BIN") {
            bool ok = loadFromFile(type, query.value, true);
            changed = ok;
            return ok;
        }

        if (type == 'M') {
            if (cmd == "MINIT") { resetStructure('M'); changed = true; }
            else if (cmd == "MPUSH") { currentArray.push_back(query.value); changed = true; }
            else if (cmd == "MGET") { cout << "-> " << currentArray.get((size_t)query.number) << "\n"; }
            else if (cmd == "MSET" || cmd == "MREPLACE") { currentArray.replace((size_t)query.number, query.value); changed = true; }
            else if (cmd == "MLENGTH") { cout << "-> " << currentArray.length() << "\n"; }
            else if (cmd == "MPRINT") { currentArray.print(); }
            else if (cmd == "MINSERT") { currentArray.insert_at((size_t)query.number, query.value); changed = true; }
            else if (cmd == "MREMOVE") { currentArray.remove_at((size_t)query.number); changed = true; }
        }
        else if (type == 'F') {
            if (cmd == "FINIT") { resetStructure('F'); changed = true; }
            else if (cmd == "FPUSH_FRONT") { singlyList.push_front(query.value); changed = true; }
            else if (cmd == "FPUSH_BACK") { singlyList.push_back(query.value); changed = true; }
            else if (cmd == "FPOP_FRONT") { singlyList.pop_front(); changed = true; }
            else if (cmd == "FPOP_BACK") { singlyList.pop_back(); changed = true; }
            else if (cmd == "FFIND") {
                singly::SinglyLinkedList::Node* found = singlyList.find_by_value(query.value);
                cout << (found ? "-> Found" : "-> Not found") << "\n";
            }
            else if (cmd == "FREMOVE") { changed = singlyList.remove_by_value(query.value); }
            else if (cmd == "FINSERT_AFTER") {
                singly::SinglyLinkedList::Node* target = singlyList.find_by_value(query.value);
                if (target) { singlyList.insert_after(target, query.value2); changed = true; }
            }
            else if (cmd == "FINSERT_BEFORE") {
                singly::SinglyLinkedList::Node* target = singlyList.find_by_value(query.value);
                if (target) { singlyList.insert_before(target, query.value2); changed = true; }
            }
            else if (cmd == "FREMOVE_AFTER") {
                singly::SinglyLinkedList::Node* target = singlyList.find_by_value(query.value);
                if (target) { singlyList.remove_after(target); changed = true; }
            }
            else if (cmd == "FREMOVE_BEFORE") {
                singly::SinglyLinkedList::Node* target = singlyList.find_by_value(query.value);
                if (target) { singlyList.remove_before(target); changed = true; }
            }
            else if (cmd == "FGET_FRONT") { cout << "-> " << singlyList.get_front() << "\n"; }
            else if (cmd == "FGET_BACK") { cout << "-> " << singlyList.get_back() << "\n"; }
            else if (cmd == "FPRINT") { singlyList.print(); }
        }
        else if (type == 'L') {
            if (cmd == "LINIT") { resetStructure('L'); changed = true; }
            else if (cmd == "LPUSH_FRONT") { doublyList.push_front(query.value); changed = true; }
            else if (cmd == "LPUSH_BACK") { doublyList.push_back(query.value); changed = true; }
            else if (cmd == "LPOP_FRONT") { doublyList.pop_front(); changed = true; }
            else if (cmd == "LPOP_BACK") { doublyList.pop_back(); changed = true; }
            else if (cmd == "LFIND") {
                doubly::DoublyLinkedList::Node* found = doublyList.find(query.value);
                cout << (found ? "-> Found" : "-> Not found") << "\n";
            }
            else if (cmd == "LREMOVE") { changed = doublyList.remove_by_value(query.value); }
            else if (cmd == "LINSERT_AFTER") {
                doubly::DoublyLinkedList::Node* target = doublyList.find(query.value);
                if (target) { doublyList.insert_after(target, query.value2); changed = true; }
            }
            else if (cmd == "LINSERT_BEFORE") {
                doubly::DoublyLinkedList::Node* target = doublyList.find(query.value);
                if (target) { doublyList.insert_before(target, query.value2); changed = true; }
            }
            else if (cmd == "LREMOVE_AFTER") {
                doubly::DoublyLinkedList::Node* target = doublyList.find(query.value);
                if (target) { doublyList.remove_after(target); changed = true; }
            }
            else if (cmd == "LREMOVE_BEFORE") {
                doubly::DoublyLinkedList::Node* target = doublyList.find(query.value);
                if (target) { doublyList.remove_before(target); changed = true; }
            }
            else if (cmd == "LGET_FRONT") { cout << "-> " << doublyList.get_front() << "\n"; }
            else if (cmd == "LGET_BACK") { cout << "-> " << doublyList.get_back() << "\n"; }
            else if (cmd == "LPRINT_F") { doublyList.print_forward(); }
            else if (cmd == "LPRINT_B") { doublyList.print_backward(); }
        }
        else if (type == 'Q') {
            if (cmd == "QINIT") { resetStructure('Q'); changed = true; }
            else if (cmd == "QPUSH") { currentQueue.push(query.value); changed = true; }
            else if (cmd == "QPOP") { currentQueue.pop(); changed = true; }
            else if (cmd == "QPRINT") { currentQueue.print(); }
        }
        else if (type == 'S') {
            if (cmd == "SINIT") { resetStructure('S'); changed = true; }
            else if (cmd == "SPUSH") { currentStack.push(query.value); changed = true; }
            else if (cmd == "SPOP") { currentStack.pop(); changed = true; }
            else if (cmd == "SPRINT") { currentStack.print(); }
        }
        else if (type == 'A') {
            if (cmd == "AINIT") { resetStructure('A'); changed = true; }
            else if (cmd == "AINSERT") { currentAVL.insert(query.number); changed = true; }
            else if (cmd == "AREMOVE") { changed = currentAVL.remove(query.number); }
            else if (cmd == "AFIND") {
                cout << (currentAVL.search(query.number) ? "-> Found" : "-> Not found") << "\n";
            }
            else if (cmd == "APRINT") { currentAVL.print(); }
        }
        else if (type == 'H') {
            if (cmd == "HINIT") { resetStructure('H'); changed = true; }
            else if (cmd == "HINSERT") { currentHash->insert(query.value, query.value2); changed = true; }
            else if (cmd == "HFIND") {
                string res = currentHash->find(query.value);
                cout << (!res.empty() ? "-> " + res : "-> Not found") << "\n";
            }
            else if (cmd == "HREMOVE") { changed = currentHash->remove(query.value); }
            else if (cmd == "HPRINT") { currentHash->debugPrint(); }
        }
        else {
            return false;
        }
    } catch (const exception& e) {
        cerr << "Error: " << e.what() << "\n";
        return false;
    }
    return true;
}

int main(int argc, char* argv[]) {
    string filename, text;
    Query query;

    if (!parseArguments(argc, argv, filename, text)) {
        cerr << "Формат: ./dbms --file <file.txt|file.bin> --query '<COMMAND> <name> [args]'\n";
        delete currentHash;
        return 1;
    }

    if (!parseQuery(text, query)) {
        cerr << "Ошибка: Неизвестная команда или неверные аргументы.\n";
        delete currentHash;
        return 1;
    }

    char type = query.command[0];
    if (string("MFLQSAH").find(type) == string::npos) {
        cerr << "Ошибка: Неизвестный тип структуры.\n";
        delete currentHash;
        return 1;
    }

    bool binary = isBinaryFile(filename);
    error_code error;
    bool exists = filesystem::exists(filename, error);

    if (exists && !error) {
        if (!loadFromFile(type, filename, binary)) {
            cerr << "Ошибка чтения файла данных.\n";
            delete currentHash;
            return 1;
        }
    } else if (!canCreate(query.command)) {
        cerr << "Ошибка: Файл не найден, а команда не создаёт структуру.\n";
        delete currentHash;
        return 1;
    } else {
        resetStructure(type);
    }

    bool changed = false;
    bool success = executeCommand(type, query, changed);

    if (success && changed) {
        success = saveToFile(type, filename, binary);
    }

    delete currentHash;

    if (!success) {
        cerr << "Ошибка выполнения команды или записи в файл.\n";
        return 1;
    }

    return 0;
}
