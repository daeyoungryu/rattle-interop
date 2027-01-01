// SPDX-License-Identifier: MIT
#pragma once
#include "rattle_ngram.h"
#include <stdexcept>
#include <string>
#include <string_view>

namespace rattle_ngram {
inline std::string invoke(int mode, std::string_view in) {
    struct Owner {
        rattle_ngram_buffer v{};
        ~Owner() { rattle_ngram_free(&v); }
        Owner() = default;
        Owner(const Owner&) = delete;
        Owner& operator=(const Owner&) = delete;
    } result;
    auto status = rattle_ngram_invoke(mode, reinterpret_cast<const uint8_t*>(in.data()), in.size(), &result.v);
    if (status) throw std::runtime_error("rattle_ngram error " + std::to_string(status));
    if (!result.v.len) return {};
    return {reinterpret_cast<const char*>(result.v.data), result.v.len};
}
inline std::string json(std::string_view in) { return invoke(1, in); }
inline std::string call(std::string_view in) { return invoke(0, in); }
}
