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

pub struct Buffer {
    buffer: u32,
}

impl Buffer {
    pub fn create(type_: u32, data_size: isize, data: *const std::ffi::c_void, usage: u32) -> Buffer {
        let mut buffer = 0;
        unsafe {
            gl::GenBuffers(1, &mut buffer);
            log::info!("Created buffer({})", buffer);
            gl::BindBuffer(type_, buffer);
            gl::BufferData(type_, data_size, data, usage);
        }
        Buffer { buffer }
    }

    pub fn set(&self, type_: u32, data_size: isize, data: *const std::ffi::c_void, usage: u32) {
        unsafe {
            gl::BindBuffer(type_, self.buffer);
            gl::BufferData(type_, data_size, data, usage);
        }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &mut self.buffer);
        }
        log::info!("Dropped buffer({})", self.buffer);
    }
}