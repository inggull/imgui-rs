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

pub enum Error {
    ReadFileError(String, std::io::Error),
    CompileShaderError(String, String),
    LinkProgramError(String),
    ImageError(String, image::ImageError),
    FontError(String),
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::ReadFileError(file_path, description) => {
                write!(f, "Failed to read file from file path: \"{}\"\n{}", file_path, description)
            }
            Error::CompileShaderError(file_path, description) => {
                write!(f, "Failed to compile shader from file path: \"{}\"\n{}", file_path, description)
            }
            Error::LinkProgramError(description) => {
                write!(f, "Failed to link program\n{}", description)
            }
            Error::ImageError(file_path, description) => {
                write!(f, "Failed to open image from file path: \"{}\"\n{}", file_path, description)
            }
            Error::FontError(file_path) => {
                write!(f, "Failed to construct font from file path: \"{}\"", file_path)
            }
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}