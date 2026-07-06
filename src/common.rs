// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub fn c_str_to_string(c_str: *const std::ffi::c_char) -> Option<String> {
    unsafe {
        if c_str.is_null() {
            None
        } else {
            let byte = std::ffi::CStr::from_ptr(c_str).to_bytes();
            let str = String::from_utf8_lossy(byte).into_owned();
            Some(str)
        }
    }
}
