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

use crate::{common, errors};

pub struct Shader {
    shader: u32,
}

impl Shader {
    pub fn create<S>(file_path: S, type_: u32) -> Result<Shader, errors::Error> where S: AsRef<str> {
        let shader;
        // Load shader file
        let text = std::fs::read(file_path.as_ref()).map_err(|e|errors::Error::ReadFileError(file_path.as_ref().to_owned(), e))?;
        let text_len = text.len() as i32;
        // Create and compile shader
        unsafe {
            shader = gl::CreateShader(type_); // 쉐이더 핸들을 정수 형태로 반환
            // 하나의 쉐이더에 여러 개의 소스 코드를 전달할 수 있다
            gl::ShaderSource(shader, 1, &text.as_ptr().cast(), &text_len);
            gl::CompileShader(shader);

            // Check compile error
            let mut success = 0;
            gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut info_log = [0i8; 1024];
                let mut length = 0;
                gl::GetShaderInfoLog(shader, 1024, &mut length, info_log.as_mut_ptr());
                let reason = common::c_str_to_string(info_log.as_ptr()).unwrap_or("".to_owned());
                return Err(errors::Error::CompileShaderError(file_path.as_ref().to_owned(), reason))
            }
        }
        Ok(Shader { shader })
    }

    pub fn get(&self) -> u32 {
        self.shader
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteShader(self.shader);
        }
        log::info!("Dropped shader({})", self.shader);
    }
}