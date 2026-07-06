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

pub struct VertexArray {
    vertex_array: u32,
}

impl VertexArray {
    pub fn create() -> VertexArray {
        let mut vertex_array = 0;
        unsafe {
            gl::GenVertexArrays(1, &mut vertex_array);
        }
        log::info!("Created vertex array({})", vertex_array);
        VertexArray { vertex_array }
    }

    pub fn set(&self, index: u32, size: i32, type_: u32, normalized: u8, stride: i32, offset: *const std::ffi::c_void) {
        unsafe {
            gl::BindVertexArray(self.vertex_array);
            gl::EnableVertexAttribArray(index);
            gl::VertexAttribPointer(index, size, type_, normalized, stride, offset);
        }
    }

    pub fn bind(&self) {
        unsafe {
            gl::BindVertexArray(self.vertex_array);
        }
    }
}

impl Drop for VertexArray {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &mut self.vertex_array);
        }
        log::info!("Dropped vertex array({})", self.vertex_array);
    }
}