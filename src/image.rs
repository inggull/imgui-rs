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

use image::EncodableLayout;
use crate::errors;

pub struct Image {
    width: u32,
    height: u32,
    channel_count: u8,
    data: Vec<u8>,
}

impl Image {
    pub fn create<S>(file_path: S) -> Result<Image, errors::Error> where S: AsRef<str> {
        // 이미지 파일과 OpenGL은 이미지의 시작점이 상하 대칭 관계에 있기 때문에 불러온 이미지 파일을 상하 반전시켜야 한다
        let image = image::open(file_path.as_ref()).map_err(|e|errors::Error::ImageError(file_path.as_ref().to_owned(), e))?.flipv();
        let width = image.width();
        let height = image.height();
        let channel_count = image.color().channel_count();
        let data = image.as_bytes().to_owned();

        Ok(Image { width, height, channel_count, data })
    }

    pub fn get_width(&self) -> u32 {
        self.width
    }

    pub fn get_height(&self) -> u32 {
        self.height
    }

    pub fn get_channel_count(&self) -> u8 {
        self.channel_count
    }

    pub fn get_data(&self) -> &[u8] {
        self.data.as_bytes()
    }
}