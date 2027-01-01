#include "text_core.hpp"
#include "portable.h"
#include <cassert>
#include <iostream>

int main() {
    assert(textcore::distance("kitten", "sitting") == 3);
    assert(rp_tile_id(1,1,1) == 3);
    std::cout << "C++ native calls passed\n";
}
