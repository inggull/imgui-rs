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

use std::{cell::RefCell, rc::Rc};
use crate::errors;

// advance_width: 폰트의 너비
// ascent: 폰트의 최고점과 원점 사이의 거리
// descent: 폰트의 최저점과 원점 사이의 거리
// bearing: 원점(텍스쳐 왼쪽 상단)으로부터 텍스쳐의 위치값
// data: 픽셀당 알파값

pub struct Character {
    pub width: u32,
    pub height: u32,
    pub bearing: (f32, f32),
    pub data: Vec<u8>,
}

pub struct Font<'a> {
    font: rusttype::Font<'a>,
}

impl<'a> Font<'a> {
    pub fn create<S>(file_path: S) -> Result<Rc<RefCell<Self>>, errors::Error> where S: AsRef<str> {
        Ok(Rc::new(RefCell::new(Self { font: rusttype::Font::try_from_vec(std::fs::read(&file_path.as_ref()).map_err(|e|errors::Error::ReadFileError(file_path.as_ref().to_owned(), e))?).ok_or(errors::Error::FontError(file_path.as_ref().to_owned()))? })))
    }

    pub fn get_char_info(&self, char: char, font_height: f32) -> (f32, f32, f32, bool) {
        let scale = rusttype::Scale::uniform(font_height);
        let v_metrics = self.font.v_metrics(scale);
        let glyphs = self.font.glyph(char).scaled(scale);
        let advance_width = glyphs.h_metrics().advance_width;
        let positioned_glyphs = glyphs.positioned(rusttype::point(0.0, 0.0));
        if positioned_glyphs.pixel_bounding_box().is_some() {
            // 픽셀 정보가 있는 경우
            (advance_width, v_metrics.ascent, v_metrics.descent, true)
        } else {
            // 픽셀 정보가 없는 경우
            (advance_width, v_metrics.ascent, v_metrics.descent, false)
        }
    }

    pub fn get_char_data(&self, char: char, font_height: f32, pos_x: f32, pos_y: f32) -> (f32, Option<Character>) {
        let glyphs = self.font.glyph(char).scaled(rusttype::Scale::uniform(font_height));
        let advance_width = glyphs.h_metrics().advance_width;
        let positioned_glyphs = glyphs.positioned(rusttype::point(pos_x, pos_y));
        if let Some(bb) = positioned_glyphs.pixel_bounding_box() {
            // 픽셀 정보가 있는 경우
            let width = bb.width() as u32;
            let height = bb.height() as u32;
            let bearing_x = bb.min.x as f32;
            let bearing_y = bb.min.y as f32;
            let mut data = vec![0u8; (width * height) as usize];
            positioned_glyphs.draw(|x, y, v| {
                // x는 0에서 (width - 1)의 값을 가짐
                // y는 0에서 (height - 1)의 값을 가짐
                // v는 0에서 1의 값을 가지므로 0에서 255 사이의 값으로 변환한다
                data[(x + (height - 1 - y) * width) as usize] = (v * 255.0) as u8;
            });
            // print_char_data(width, height, &data);
            (advance_width, Some(Character { width, height, bearing: (bearing_x, bearing_y), data }))
        } else {
            // 픽셀 정보가 없는 경우
            (advance_width, None)
        }
    }
}

pub fn print_char_data(width: u32, height: u32, data: &[u8]) {
    // Ascii art test code
    let map = b" .-:=+x#%@";
    for y in 0..height {
        for x in 0..width {
            print!("{} ", map[(data[(x + (height - 1 - y) * width) as usize] as f32 / 255.0 * 9.0) as usize] as char);
        }
        print!("\n");
    }
}