#pragma once
#include "text_core.h"
#include <string_view>
#include <stdexcept>

namespace textcore {
// Byte units, including any embedded NUL. All storage remains with the caller.
inline int distance(std::string_view a, std::string_view b) {
    auto r = tc_bytes_v1(TC_EDIT, reinterpret_cast<const uint8_t *>(a.data()), a.size(),
                         reinterpret_cast<const uint8_t *>(b.data()), b.size());
    if (r == TC_LIMIT) throw std::length_error("over 8192 bytes");
    if (r < 0) throw std::runtime_error("text core error");
    return r;
}
}
