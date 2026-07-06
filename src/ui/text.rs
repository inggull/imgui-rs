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
use nalgebra_glm as glm;
use crate::{errors, gl::{shader, program, vertex_array, buffer, texture}, ui};

pub struct Text<'a> {
    // property
    ratio: (f32, f32),
    width: f32,
    height: f32,
    local_pos: (f32, f32),
    base_pos: (f32, f32),
    global_pos: (f32, f32),
    content: Vec<(char, f32, ui::Color, Rc<RefCell<ui::font::Font<'a>>>)>,
    align_type: ui::AlignType,
    lines: Vec<(u32, f32, f32, f32)>,

    // objects
    objects: Vec<Object>,
}

impl<'a> Text<'a> {
    pub fn create(width: f32, content: Vec<(char, f32, ui::Color, Rc<RefCell<ui::font::Font<'a>>>)>, align_type: ui::AlignType, ratio: (f32, f32)) -> Result<Self, errors::Error> {
        let mut text = Self { ratio, width, height: 0.0, local_pos: (0.0, 0.0), base_pos: (0.0, 0.0), global_pos: (0.0, 0.0), content, align_type, lines: Vec::new(), objects: Vec::new() };
        text.scan_lines();
        text.arrange_content()?;
        Ok(text)
    }

    pub fn get_height(&self) -> f32 {
        self.height
    }

    pub fn set_ratio(&mut self, ratio_x: Option<f32>, ratio_y: Option<f32>) {
        if let Some(ratio_x) = ratio_x {
            self.ratio.0 = ratio_x;
        }
        if let Some(ratio_y) = ratio_y {
            self.ratio.1 = ratio_y;
        }
        for object in &mut self.objects {
            object.set_ratio(ratio_x, ratio_y);
        }
    }

    pub fn set_width(&mut self, width: f32) -> Result<(), errors::Error> {
        if self.width != width {
            self.width = width;
            self.scan_lines();
            self.arrange_content()?;
        }
        Ok(())
    }

    pub fn set_local_pos(&mut self, x: Option<f32>, y: Option<f32>) {
        let global_pos_x;
        let global_pos_y;
        if let Some(x) = x {
            self.local_pos.0 = x;
            self.global_pos.0 = self.base_pos.0 + self.local_pos.0;
            global_pos_x = Some(self.global_pos.0);
        } else {
            global_pos_x = None;
        }
        if let Some(y) = y {
            self.local_pos.1 = y;
            self.global_pos.1 = self.base_pos.1 + self.local_pos.1;
            global_pos_y = Some(self.global_pos.1);
        } else {
            global_pos_y = None;
        }
        for object in &mut self.objects {
            object.set_base_pos(global_pos_x, global_pos_y);
        }
    }

    pub fn set_base_pos(&mut self, x: Option<f32>, y: Option<f32>) {
        let global_pos_x;
        let global_pos_y;
        if let Some(x) = x {
            self.base_pos.0 = x;
            self.global_pos.0 = self.base_pos.0 + self.local_pos.0;
            global_pos_x = Some(self.global_pos.0);
        } else {
            global_pos_x = None;
        }
        if let Some(y) = y {
            self.base_pos.1 = y;
            self.global_pos.1 = self.base_pos.1 + self.local_pos.1;
            global_pos_y = Some(self.global_pos.1);
        } else {
            global_pos_y = None;
        }
        for object in &mut self.objects {
            object.set_base_pos(global_pos_x, global_pos_y);
        }
    }

    pub fn clear_content(&mut self) {
        self.content.clear();
        self.lines.clear();
        self.objects.clear();
    }

    pub fn set_content(&mut self, content: Vec<(char, f32, ui::Color, Rc<RefCell<ui::font::Font<'a>>>)>) -> Result<(), errors::Error> {
        self.content = content;
        Ok(())
    }

    pub fn set_color(&mut self, index: usize, color: ui::Color) {
        if index < self.objects.len() {
            self.objects[index].set_color(color);
        }
    }

    pub fn set_color_all(&mut self, color: ui::Color) {
        for object in &mut self.objects {
            object.set_color(color);
        }
    }

    pub fn set_align_type(&mut self, align_type: ui::AlignType) -> Result<(), errors::Error> {
        if self.align_type != align_type {
            self.align_type = align_type;
            self.arrange_content()?;
        }
        Ok(())
    }

    pub fn scan_lines(&mut self) {
        self.lines.clear();
        let max_width = self.width;
        let mut num_chars_per_line = 0;
        let mut width = 0.0;
        let mut subtract = 0.0;
        let mut height = 0.0;
        let mut advance_width;
        let mut ascent;
        let mut descent;
        let mut have_bound;
        let mut max_ascent = 0.0;
        let mut min_descent = 0.0;
        // 한 줄에 들어있는 문자 수와 한 줄의 가능한 넓이와 높이를 먼저 탐색한다
        for (char, font_height, color, font) in &self.content {
            // 현재 오브젝트의 위치를 바탕으로 글리프를 불러온다
            (advance_width, ascent, descent, have_bound) = font.borrow().get_char_info(*char, *font_height);
            if have_bound {
                // 줄의 첫 번째 문자 이후에 픽셀 정보가 있는 문자가 추가되면서 넓이 제한을 초과할 경우 줄을 바꾸고 관련 변수를 초기화한다
                if max_width < width + advance_width && 1 < num_chars_per_line {
                    // 픽셀 정보가 없는 문자는 넓이에 포함하지 않는다
                    width -= subtract;
                    self.lines.push((num_chars_per_line, width, max_ascent, min_descent));
                    // 줄을 바꾼다
                    height += max_ascent - min_descent;
                    // 관련 변수를 초기화한다
                    max_ascent = 0.0;
                    min_descent = 0.0;
                    width = 0.0;
                    num_chars_per_line = 0;
                }
                // 픽셀 정보가 있는 문자인 경우에만 줄의 최대 높이를 갱신한다
                if max_ascent < ascent {
                    max_ascent = ascent;
                }
                if descent < min_descent {
                    min_descent = descent;
                }
                subtract = 0.0;
            } else {
                // 픽셀 정보가 없는 문자가 나오면 픽셀 정보가 있는 문자가 나올 때까지 넓이를 저장한다
                subtract += advance_width;
            }
            num_chars_per_line += 1;
            width += advance_width;
        }
        width -= subtract;
        self.lines.push((num_chars_per_line, width, max_ascent, min_descent));
        // 줄을 바꾼다
        height += max_ascent - min_descent;
        self.height = height;
    }

    pub fn arrange_content(&mut self) -> Result<(), errors::Error> {
        self.objects.clear();
        let mut width;
        let mut height = 0.0;
        let mut content = self.content.iter();
        let mut char;
        let mut advance_width;
        let mut char_data;
        // 줄마다 들어있는 정보를 바탕으로 오브젝트를 배열한다
        unsafe {
            gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
        }
        for (num_chars_per_line, line_width, line_ascent, line_descent) in &self.lines {
            match self.align_type {
                ui::AlignType::Left => width = 0.0,
                ui::AlignType::Center => width = (self.width - *line_width) / 2.0,
                ui::AlignType::Right => width = self.width - *line_width,
            }
            height += *line_ascent;
            for _i in 0..*num_chars_per_line {
                // 문자 데이터를 얻고, 픽셀 정보가 있는 문자에서만 오브젝트를 생성한다
                char = content.next().unwrap();
                (advance_width, char_data) = char.3.borrow().get_char_data(char.0, char.1, self.global_pos.0 + width, self.global_pos.1 + height);
                if let Some(char_data) = char_data {
                    let mut object = Object::create(char_data.width as f32, char_data.height as f32, self.ratio)?;
                    object.set_base_pos(Some(self.global_pos.0), Some(self.global_pos.1));
                    object.set_color(char.2);
                    object.set_bitmap(char_data.width, char_data.height, &char_data.data);
                    object.set_local_pos(Some(char_data.bearing.0 as f32 - self.global_pos.0), Some(char_data.bearing.1 as f32 - self.global_pos.1));
                    self.objects.push(object);
                }
                width += advance_width;
            }
            height -= *line_descent;
        }
        unsafe {
            gl::PixelStorei(gl::UNPACK_ALIGNMENT, 4);
        }
        Ok(())
    }

    pub fn render(&mut self) {
        for object in &mut self.objects {
            object.render();
        }
    }
}

struct Object {
    // property
    ratio: (f32, f32),
    width: f32,
    height: f32,
    local_pos: (f32, f32),
    base_pos: (f32, f32),
    global_pos: (f32, f32),
    color: ui::Color,

    // shader
    vertices: [f32; 36],
    indices: [u32; 6],
    program: program::Program,
    vao: vertex_array::VertexArray,
    vbo: buffer::Buffer,
    ebo: buffer::Buffer,
    tbo: texture::Texture,

    // update
    update: [bool; 3], // [ratio_width, ratio_height, color]
}

impl Object {
    fn create(width: f32, height: f32, ratio: (f32, f32)) -> Result<Self, errors::Error> {
        // property
        let color = ui::Color::from_palette(ui::Palette::Black);
        let vertices: [f32; 36] = [
            -1.0, 1.0, 0.0, color.r, color.g, color.b, color.a, 0.0, 1.0,
            -1.0 + width * ratio.0, 1.0, 0.0, color.r, color.g, color.b, color.a, 1.0, 1.0,
            -1.0, 1.0 - height * ratio.1, 0.0, color.r, color.g, color.b, color.a, 0.0, 0.0,
            -1.0 + width * ratio.0, 1.0 - height * ratio.1, 0.0, color.r, color.g, color.b, color.a, 1.0, 0.0,
        ];
        let indices: [u32; 6] = [
            0, 1, 2,
            1, 2, 3,
        ];
        let vertex_shader = shader::Shader::create("shader/text.vert", gl::VERTEX_SHADER)?;
        let fragment_shader = shader::Shader::create("shader/text.frag", gl::FRAGMENT_SHADER)?;
        log::info!("Created vertex shader({})", vertex_shader.get());
        log::info!("Created fragment shader({})", fragment_shader.get());
        let program = program::Program::create(vec![&vertex_shader, &fragment_shader])?;
        log::info!("Created program({})", program.get());
        program.use_();
        let vao = vertex_array::VertexArray::create();
        vao.bind();
        let vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&vertices).cast_signed(), vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 0) as *const _);
        vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 3) as *const _);
        vao.set(2, 2, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 7) as *const _);
        let tbo = texture::Texture::create();
        Ok(Self { ratio, width, height, local_pos: (0.0, 0.0), base_pos: (0.0, 0.0), global_pos: (0.0, 0.0), color, vertices, indices, program, vao, vbo, ebo, tbo, update: [false; 3] })
    }

    fn set_ratio(&mut self, ratio_x: Option<f32>, ratio_y: Option<f32>) {
        if let Some(ratio_x) = ratio_x {
            self.ratio.0 = ratio_x;
            self.update[0] = true;
        }
        if let Some(ratio_y) = ratio_y {
            self.ratio.1 = ratio_y;
            self.update[1] = true;
        }
    }

    fn set_local_pos(&mut self, x: Option<f32>, y: Option<f32>) {
        if let Some(x) = x {
            self.local_pos.0 = x;
            self.global_pos.0 = self.base_pos.0 + self.local_pos.0;
        }
        if let Some(y) = y {
            self.local_pos.1 = y;
            self.global_pos.1 = self.base_pos.1 + self.local_pos.1;
        }
    }

    fn set_base_pos(&mut self, x: Option<f32>, y: Option<f32>) {
        if let Some(x) = x {
            self.base_pos.0 = x;
            self.global_pos.0 = self.base_pos.0 + self.local_pos.0;
        }
        if let Some(y) = y {
            self.base_pos.1 = y;
            self.global_pos.1 = self.base_pos.1 + self.local_pos.1;
        }
    }

    fn set_color(&mut self, color: ui::Color) {
        if self.color != color {
            self.color = color;
            self.update[2] = true;
        }
    }

    fn set_bitmap(&mut self, width: u32, height: u32, bitmap: &[u8]) {
        self.tbo.set_bitmap(width, height, bitmap);
    }

    fn update(&mut self) {
        if self.update[0] {
            self.vertices[9] = -1.0 + self.width * self.ratio.0;
            self.vertices[27] = -1.0 + self.width * self.ratio.0;
            self.update[0] = false;
        }
        if self.update[1] {
            self.vertices[19] = 1.0 - self.height * self.ratio.1;
            self.vertices[28] = 1.0 - self.height * self.ratio.1;
            self.update[1] = false;
        }
        if self.update[2] {
            for i in 0..4 {
                self.vertices[9 * i + 3] = self.color.r;
                self.vertices[9 * i + 4] = self.color.g;
                self.vertices[9 * i + 5] = self.color.b;
                self.vertices[9 * i + 6] = self.color.a;
            }
            self.update[2] = false;
        }
        self.vao.bind();
        self.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.vertices).cast_signed(), self.vertices.as_ptr().cast(), gl::STATIC_DRAW);
    }

    fn render(&mut self) {
        // 버텍스에 업데이트가 필요한지 확인한다
        for update in self.update {
            if update {
                self.update();
                break;
            }
        }
        let model = glm::translate(&glm::Mat4::identity(), &glm::vec3(self.global_pos.0 * self.ratio.0, -1.0 * self.global_pos.1 * self.ratio.1, 0.0));
        let transform = model;
        self.program.use_();
        self.vao.bind();
        unsafe {
            self.program.set_uniform_matrix4fv("transform\0", &transform);
            gl::ActiveTexture(gl::TEXTURE0);
            self.tbo.bind();
            self.program.set_uniform1i("texture0\0", 0);
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
        }
    }
}