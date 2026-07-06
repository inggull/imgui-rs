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

use crate::image;

pub struct Texture {
    texture: u32,
}

impl Texture {
    pub fn create() -> Texture {
        let mut texture = 0;
        unsafe {
            gl::GenTextures(1, &mut texture);
            log::info!("Created texture({})", texture);
            // bind and set default filter and wrap option
            gl::BindTexture(gl::TEXTURE_2D, texture);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE.cast_signed());
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE.cast_signed());
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR.cast_signed());
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR.cast_signed());
        }
        Texture { texture }
    }

    pub fn bind(&self) {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.texture);
        }
    }

    pub fn set_filter(&self, min_filter: u32, mag_filter: u32) {
        self.bind();
        unsafe {
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, min_filter.cast_signed());
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, mag_filter.cast_signed());
        }
    }

    pub fn set_wrap(&self, wrap_s: u32, wrap_t: u32) {
        self.bind();
        unsafe {
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap_s.cast_signed());
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap_t.cast_signed());
        }
    }

    pub fn set_texture(&self, image: &image::Image) {
        self.bind();
        unsafe {
            gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA.cast_signed(), image.get_width().cast_signed(), image.get_height().cast_signed(), 0,
                match image.get_channel_count() {
                    1 => gl::RED,
                    2 => gl::RG,
                    3 => gl::RGB,
                    _ => gl::RGBA,
                },
                gl::UNSIGNED_BYTE, image.get_data().as_ptr().cast()
            );
            gl::GenerateMipmap(gl::TEXTURE_2D);
        }
    }

    pub fn set_bitmap(&self, width: u32, height: u32, bitmap: &[u8]) {
        self.bind();
        unsafe {
            gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RED.cast_signed(), width.cast_signed(), height.cast_signed(), 0, gl::RED, gl::UNSIGNED_BYTE, bitmap.as_ptr().cast());
            gl::GenerateMipmap(gl::TEXTURE_2D);
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, &mut self.texture);
        }
        log::info!("Dropped texture({})", self.texture);
    }
}