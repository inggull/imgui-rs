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
use crate::{errors, image, gl::{shader, program, vertex_array, buffer, texture}, ui};

struct Border {
    size: f32,
    color: ui::Color,
    vertices: [f32; 28], // 7 * 4
    indices: [u32; 6],
    vao: vertex_array::VertexArray,
    vbo: buffer::Buffer,
    ebo: buffer::Buffer,
}

struct Content {
    width: f32,
    height: f32,
    color: ui::Color,
    vertices: [f32; 36], // 9 * 4
    indices: [u32; 6],
    vao: vertex_array::VertexArray,
    vbo: buffer::Buffer,
    ebo: buffer::Buffer,
}

#[derive(PartialEq, Eq)]
pub enum ShaderType {
    Color,
    Texture,
    Mix,
}

pub struct Object<'a> {
    // property
    tag: ui::Tag,
    name: String,
    ratio: (f32, f32),
    width: f32,
    height: f32,
    base_pos: (f32, f32),
    local_pos: (f32, f32),
    global_pos: (f32, f32),
    border_top: Border,
    border_right: Border,
    border_bottom: Border,
    border_left: Border,
    padding_top: f32,
    padding_right: f32,
    padding_bottom: f32,
    padding_left: f32,
    background_color: ui::Color,
    content: Content,
    foreground_color: ui::Color,
    text: Option<ui::text::Text<'a>>,

    // shader
    program: program::Program,
    shader_type: ShaderType,
    tbo: texture::Texture,

    // event
    moving: bool,
    sizing: [bool; 4],
    pressed: bool,
    closed: bool,
    cursor_pos: (f32, f32),
    mouse_on_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    mouse_off_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    mouse_down_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    mouse_up_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    mouse_unclick_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    focused_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    unfocused_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,

    // update
    update: [bool; 17], // [ratio_width, ratio_height, width, height, border_top_size, border_right_size, border_bottom_size, border_left_size, padding_top, padding_right, padding_bottom, padding_left, border_top_color, border_right_color, border_bottom_color, border_left_color, content_color]
}

impl<'a> ui::Ui for Object<'a> {
    fn get_tag(&self) -> ui::Tag {
        self.tag
    }

    fn get_ratio(&self) -> (f32, f32) {
        self.ratio
    }

    fn get_local_pos(&self) -> (f32, f32) {
        self.local_pos
    }

    fn get_global_pos(&self) -> (f32, f32) {
        self.global_pos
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
        if let Some(text) = &mut self.text {
            text.set_ratio(ratio_x, ratio_y);
        }
    }

    fn set_width(&mut self, width: f32) {
        if self.width != width {
            self.width = width;
            self.update[2] = true;
        }
    }

    fn set_height(&mut self, height: f32) {
        if self.height != height {
            self.height = height;
            self.update[3] = true;
        }
    }

    fn set_local_pos(&mut self, x: Option<f32>, y: Option<f32>) {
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
        if let Some(text) = &mut self.text {
            text.set_base_pos(global_pos_x, global_pos_y);
        }
    }

    fn set_base_pos(&mut self, x: Option<f32>, y: Option<f32>) {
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
        if let Some(text) = &mut self.text {
            text.set_base_pos(global_pos_x, global_pos_y);
        }
    }

    fn set_global_pos(&mut self, x: Option<f32>, y: Option<f32>) {
        if let Some(x) = x {
            self.local_pos.0 = self.local_pos.0 + (x - self.global_pos.0);
            self.global_pos.0 = x;
        }
        if let Some(y) = y {
            self.local_pos.1 = self.local_pos.1 + (y - self.global_pos.1);
            self.global_pos.1 = y;
        }
        if let Some(text) = &mut self.text {
            text.set_base_pos(x, y);
        }
    }

    fn is_moving(&self) -> bool {
        self.moving
    }

    fn is_sizing(&self) -> [bool; 4] {
        self.sizing
    }

    fn is_closed(&self) -> bool {
        self.closed
    }

    fn set_moving(&mut self, moving: bool) {
        self.moving = moving;
    }

    fn set_sizing(&mut self, sizing: [bool; 4]) {
        self.sizing = sizing;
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
        // border top
        if 0.0 < self.border_top.size {
            self.border_top.vao.bind();
            unsafe {
                self.program.set_uniform_matrix4fv("transform\0", &transform);
                self.program.set_uniform1i("shader_type\0", 0);
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
            }
        }
        // border right
        if 0.0 < self.border_right.size {
            self.border_right.vao.bind();
            unsafe {
                self.program.set_uniform_matrix4fv("transform\0", &transform);
                self.program.set_uniform1i("shader_type\0", 0);
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
            }
        }
        // border bottom
        if 0.0 < self.border_bottom.size {
            self.border_bottom.vao.bind();
            unsafe {
                self.program.set_uniform_matrix4fv("transform\0", &transform);
                self.program.set_uniform1i("shader_type\0", 0);
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
            }
        }
        // border left
        if 0.0 < self.border_left.size {
            self.border_left.vao.bind();
            unsafe {
                self.program.set_uniform_matrix4fv("transform\0", &transform);
                self.program.set_uniform1i("shader_type\0", 0);
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
            }
        }
        //content
        if 0.0 < self.content.width && 0.0 < self.content.height && (self.content.color.a != 0.0 || self.shader_type == ShaderType::Texture) {
            self.content.vao.bind();
            unsafe {
                self.program.set_uniform_matrix4fv("transform\0", &transform);
                if self.shader_type == ShaderType::Texture {
                    gl::ActiveTexture(gl::TEXTURE0);
                    self.tbo.bind();
                    self.program.set_uniform1i("texture0\0", 0);
                }
                match self.shader_type {
                    ShaderType::Color => self.program.set_uniform1i("shader_type\0", 0),
                    ShaderType::Texture => self.program.set_uniform1i("shader_type\0", 1),
                    ShaderType::Mix => self.program.set_uniform1i("shader_type\0", 2),
                }
                gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, std::ptr::null());
            }
        }
        if let Some(text) = &mut self.text {
            text.render();
        }
    }

    fn is_cursor_on(&self, cursor_pos_x: f32, cursor_pos_y: f32) -> bool {
        // 자신의 영역을 탐색한다
        if self.global_pos.0 <= cursor_pos_x && cursor_pos_x < self.global_pos.0 + self.width && self.global_pos.1 <= cursor_pos_y && cursor_pos_y < self.global_pos.1 + self.height {
            return true;
        }
        false
    }

    fn cursor_pos_callback(&mut self, cursor_pos_x: f32, cursor_pos_y: f32) {
        // 기본 이벤트 함수
        self.cursor_pos = (cursor_pos_x, cursor_pos_y);
    }

    fn mouse_unclick_callback(&mut self) {
        if self.pressed {
            log::info!("{}({:?}): unpressed", self.name, self.tag);
            // 커스텀 이벤트 함수를 호출한다
            (self.mouse_unclick_callback.clone().borrow_mut())(self);
            // 기본 이벤트 함수
            self.pressed = false;
        }
    }

    fn mouse_on_callback(&mut self) {
        log::info!("{}({:?}): mouse on", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_on_callback.clone().borrow_mut())(self);
    }

    fn mouse_off_callback(&mut self) {
        log::info!("{}({:?}): mouse off", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_off_callback.clone().borrow_mut())(self);
    }

    fn mouse_down_callback(&mut self) {
        log::info!("{}({:?}): mouse down", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_down_callback.clone().borrow_mut())(self);
        // 기본 이벤트 함수
        self.pressed = true;
    }

    fn mouse_up_callback(&mut self) {
        if self.pressed {
            self.pressed = false;
            log::info!("{}({:?}): unpressed", self.name, self.tag);
        }
        log::info!("{}({:?}): mouse up", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_up_callback.clone().borrow_mut())(self);
    }

    fn focused_callback(&mut self) {
        log::info!("{}({:?}): focused", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.focused_callback.clone().borrow_mut())(self);
    }

    fn unfocused_callback(&mut self) {
        log::info!("{}({:?}): unfocused", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.unfocused_callback.clone().borrow_mut())(self);
    }
}

impl<'a> Object<'a> {
    pub fn create(name: &str, tag: ui::Tag, width: f32, height: f32, scale: (f32, f32), ratio: (f32, f32)) -> Result<Rc<RefCell<Self>>, errors::Error> {
        // shader
        let vertex_shader = shader::Shader::create("shader/object.vert", gl::VERTEX_SHADER)?;
        let fragment_shader = shader::Shader::create("shader/object.frag", gl::FRAGMENT_SHADER)?;
        log::info!("Created vertex shader({})", vertex_shader.get());
        log::info!("Created fragment shader({})", fragment_shader.get());
        let program = program::Program::create(vec![&vertex_shader, &fragment_shader])?;
        log::info!("Created program({})", program.get());
        program.use_();

        let indices = [
            0, 1, 2,
            1, 2, 3,
        ];

        // border top left: [-1.0, 1.0, 0.0];
        // border top right: [-1.0 + width * ratio.0, 1.0, 0.0];
        // border bottom left: [-1.0, 1.0 - height * ratio.1, 0.0];
        // border bottom right: [-1.0 + width * ratio.0, 1.0 - height * ratio.1, 0.0];
        // padding top left: [-1.0 + border_left_size * ratio.0, 1.0 - border_top_size * ratio.1, 0.0];
        // padding top right: [-1.0 + (width - border_right_size) * ratio.0, 1.0 - border_top_size * ratio.1, 0.0];
        // padding bottom left: [-1.0 + border_left_size * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0];
        // padding bottom right: [-1.0 + (width - border_right_size) * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0];
        // content top left: [-1.0 + (border_left_size + padding_left) * ratio.0, 1.0 - (border_top_size + padding_top) * ratio.1, 0.0];
        // content top right: [-1.0 + (width - (border_right_size + padding_right)) * ratio.0, 1.0 - (border_top_size + padding_top) * ratio.1, 0.0];
        // content bottom left: [-1.0 + (border_left_size + padding_left) * ratio.0, 1.0 - (height - (border_bottom_size + padding_bottom)) * ratio.1, 0.0];
        // content bottom right: [-1.0 + (width - (border_right_size + padding_right)) * ratio.0, 1.0 - (height - (border_bottom_size + padding_bottom)) * ratio.1, 0.0];

        let border_top_size = 0.0;
        let border_top_color = ui::Color::from_palette(ui::Palette::Black);
        let border_right_size = 0.0;
        let border_right_color = ui::Color::from_palette(ui::Palette::Black);
        let border_bottom_size = 0.0;
        let border_bottom_color = ui::Color::from_palette(ui::Palette::Black);
        let border_left_size = 0.0;
        let border_left_color = ui::Color::from_palette(ui::Palette::Black);

        let border_top_vertices = [
            -1.0, 1.0, 0.0, border_top_color.r, border_top_color.g, border_top_color.b, border_top_color.a,
            -1.0 + width * ratio.0, 1.0, 0.0, border_top_color.r, border_top_color.g, border_top_color.b, border_top_color.a,
            -1.0 + border_left_size * ratio.0, 1.0 - border_top_size * ratio.1, 0.0, border_top_color.r, border_top_color.g, border_top_color.b, border_top_color.a,
            -1.0 + (width - border_right_size) * ratio.0, 1.0 - border_top_size * ratio.1, 0.0, border_top_color.r, border_top_color.g, border_top_color.b, border_top_color.a,
        ];
        let border_top_vao = vertex_array::VertexArray::create();
        border_top_vao.bind();
        let border_top_vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&border_top_vertices).cast_signed(), border_top_vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let border_top_ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        border_top_vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 0) as *const _);
        border_top_vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 3) as *const _);
        let border_top = Border {
            size: border_top_size,
            color: border_top_color,
            vertices: border_top_vertices,
            indices,
            vao: border_top_vao,
            vbo: border_top_vbo,
            ebo: border_top_ebo,
        };

        let border_right_vertices = [
            -1.0 + (width - border_right_size) * ratio.0, 1.0 - border_top_size * ratio.1, 0.0, border_right_color.r, border_right_color.g, border_right_color.b, border_right_color.a,
            -1.0 + width * ratio.0, 1.0, 0.0, border_right_color.r, border_right_color.g, border_right_color.b, border_right_color.a,
            -1.0 + (width - border_right_size) * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0, border_right_color.r, border_right_color.g, border_right_color.b, border_right_color.a,
            -1.0 + width * ratio.0, 1.0 - height * ratio.1, 0.0, border_right_color.r, border_right_color.g, border_right_color.b, border_right_color.a,
        ];
        let border_right_vao = vertex_array::VertexArray::create();
        border_right_vao.bind();
        let border_right_vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&border_right_vertices).cast_signed(), border_right_vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let border_right_ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        border_right_vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 0) as *const _);
        border_right_vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 3) as *const _);
        let border_right = Border {
            size: border_right_size,
            color: border_right_color,
            vertices: border_right_vertices,
            indices,
            vao: border_right_vao,
            vbo: border_right_vbo,
            ebo: border_right_ebo,
        };

        let border_bottom_vertices = [
            -1.0 + border_left_size * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0, border_bottom_color.r, border_bottom_color.g, border_bottom_color.b, border_bottom_color.a,
            -1.0 + (width - border_right_size) * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0, border_bottom_color.r, border_bottom_color.g, border_bottom_color.b, border_bottom_color.a,
            -1.0, 1.0 - height * ratio.1, 0.0, border_bottom_color.r, border_bottom_color.g, border_bottom_color.b, border_bottom_color.a,
            -1.0 + width * ratio.0, 1.0 - height * ratio.1, 0.0, border_bottom_color.r, border_bottom_color.g, border_bottom_color.b, border_bottom_color.a,
        ];
        let border_bottom_vao = vertex_array::VertexArray::create();
        border_bottom_vao.bind();
        let border_bottom_vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&border_bottom_vertices).cast_signed(), border_bottom_vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let border_bottom_ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        border_bottom_vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 0) as *const _);
        border_bottom_vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 3) as *const _);
        let border_bottom = Border {
            size: border_bottom_size,
            color: border_bottom_color,
            vertices: border_bottom_vertices,
            indices,
            vao: border_bottom_vao,
            vbo: border_bottom_vbo,
            ebo: border_bottom_ebo,
        };

        let border_left_vertices = [
            -1.0, 1.0, 0.0, border_left_color.r, border_left_color.g, border_left_color.b, border_left_color.a,
            -1.0 + border_left_size * ratio.0, 1.0 - border_top_size * ratio.1, 0.0, border_left_color.r, border_left_color.g, border_left_color.b, border_left_color.a,
            -1.0, 1.0 - height * ratio.1, 0.0, border_left_color.r, border_left_color.g, border_left_color.b, border_left_color.a,
            -1.0 + border_left_size * ratio.0, 1.0 - (height - border_bottom_size) * ratio.1, 0.0, border_left_color.r, border_left_color.g, border_left_color.b, border_left_color.a,
        ];
        let border_left_vao = vertex_array::VertexArray::create();
        border_left_vao.bind();
        let border_left_vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&border_left_vertices).cast_signed(), border_left_vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let border_left_ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        border_left_vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 0) as *const _);
        border_left_vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 7) as i32, (size_of::<f32>() * 3) as *const _);
        let border_left = Border {
            size: border_left_size,
            color: border_left_color,
            vertices: border_left_vertices,
            indices,
            vao: border_left_vao,
            vbo: border_left_vbo,
            ebo: border_left_ebo,
        };

        let padding_top = 0.0;
        let padding_right = 0.0;
        let padding_bottom = 0.0;
        let padding_left = 0.0;

        let background_color = ui::Color::from_palette(ui::Palette::White);
        let content_vertices = [
            -1.0 + (border_left_size + padding_left) * ratio.0, 1.0 - (border_top_size + padding_top) * ratio.1, 0.0, background_color.r, background_color.g, background_color.b, background_color.a, 0.0, 1.0,
            -1.0 + (width - (border_right_size + padding_right)) * ratio.0, 1.0 - (border_top_size + padding_top) * ratio.1, 0.0, background_color.r, background_color.g, background_color.b, background_color.a, 1.0, 1.0,
            -1.0 + (border_left_size + padding_left) * ratio.0, 1.0 - (height - (border_bottom_size + padding_bottom)) * ratio.1, 0.0, background_color.r, background_color.g, background_color.b, background_color.a, 0.0, 0.0,
            -1.0 + (width - (border_right_size + padding_right)) * ratio.0, 1.0 - (height - (border_bottom_size + padding_bottom)) * ratio.1, 0.0, background_color.r, background_color.g, background_color.b, background_color.a, 1.0, 0.0,
        ];
        let content_vao = vertex_array::VertexArray::create();
        content_vao.bind();
        let content_vbo = buffer::Buffer::create(gl::ARRAY_BUFFER, size_of_val(&content_vertices).cast_signed(), content_vertices.as_ptr().cast(), gl::STATIC_DRAW);
        let content_ebo = buffer::Buffer::create(gl::ELEMENT_ARRAY_BUFFER, size_of_val(&indices).cast_signed(), indices.as_ptr().cast(), gl::STATIC_DRAW);
        content_vao.set(0, 3, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 0) as *const _);
        content_vao.set(1, 4, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 3) as *const _);
        let content = Content {
            width: width - border_left_size - padding_left - padding_right - border_right_size,
            height: height - border_top_size - padding_top - padding_bottom - border_bottom_size,
            color: background_color,
            vertices: content_vertices,
            indices,
            vao: content_vao,
            vbo: content_vbo,
            ebo: content_ebo,
        };

        let shader_type = ShaderType::Color;
        let tbo = texture::Texture::create();

        let foreground_color = ui::Color::from_palette(ui::Palette::Black);
        let text = None;

        // event
        let moving = false;
        let sizing = [false; 4];
        let pressed = false;
        let closed = false;
        let cursor_pos = (0.0, 0.0);
        let mouse_on_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let mouse_off_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let mouse_down_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let mouse_up_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let mouse_unclick_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let focused_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let unfocused_callback = Rc::new(RefCell::new(|_: &mut Self| {}));

        Ok(Rc::new(RefCell::new(Self { tag, name: name.to_owned(), ratio, width, height, base_pos: (0.0, 0.0), local_pos: (0.0, 0.0), global_pos: (0.0, 0.0), border_top, border_right, border_bottom, border_left, padding_top, padding_right, padding_bottom, padding_left, background_color, content, foreground_color, text, program, shader_type, tbo, moving, sizing, pressed, closed, cursor_pos, mouse_on_callback, mouse_off_callback, mouse_down_callback, mouse_up_callback, mouse_unclick_callback, focused_callback, unfocused_callback, update: [false; 17] })))
    }

    pub fn set_border_size(&mut self, border_top_size: Option<f32>, border_right_size: Option<f32>, border_bottom_size: Option<f32>, border_left_size: Option<f32>) -> Result<(), errors::Error> {
        if let Some(border_top_size) = border_top_size {
            if 0.0 < border_top_size && self.border_top.size != border_top_size {
                self.content.height += self.border_top.size;
                self.border_top.size = border_top_size;
                self.content.height -= self.border_top.size;
                self.update[4] = true;
            }
        }
        if let Some(border_right_size) = border_right_size {
            if 0.0 < border_right_size && self.border_right.size != border_right_size {
                self.content.width += self.border_right.size;
                self.border_right.size = border_right_size;
                self.content.width -= self.border_right.size;
                self.update[5] = true;
            }
        }
        if let Some(border_bottom_size) = border_bottom_size {
            if 0.0 < border_bottom_size && self.border_bottom.size != border_bottom_size {
                self.content.height += self.border_bottom.size;
                self.border_bottom.size = border_bottom_size;
                self.content.height -= self.border_bottom.size;
                self.update[6] = true;
            }
        }
        if let Some(border_left_size) = border_left_size {
            if 0.0 < border_left_size && self.border_left.size != border_left_size {
                self.content.width += self.border_left.size;
                self.border_left.size = border_left_size;
                self.content.width -= self.border_left.size;
                self.update[7] = true;
            }
        }
        if let Some(text) = &mut self.text && self.update[4] && self.update[5] && self.update[6] && self.update[7] {
            text.set_width(self.content.width)?;
            let text_height = text.get_height();
            text.set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top + (self.content.height - text_height) / 2.0))
        }
        Ok(())
    }

    pub fn set_padding(&mut self, padding_top: Option<f32>, padding_right: Option<f32>, padding_bottom: Option<f32>, padding_left: Option<f32>) -> Result<(), errors::Error> {
        if let Some(padding_top) = padding_top {
            if 0.0 < padding_top && self.padding_top != padding_top {
                self.content.height += self.padding_top;
                self.padding_top = padding_top;
                self.content.height -= self.padding_top;
                self.update[8] = true;
            }
        }
        if let Some(padding_right) = padding_right {
            if 0.0 < padding_right && self.padding_right != padding_right {
                self.content.width += self.padding_right;
                self.padding_right = padding_right;
                self.content.width -= self.padding_right;
                self.update[9] = true;
            }
        }
        if let Some(padding_bottom) = padding_bottom {
            if 0.0 < padding_bottom && self.padding_bottom != padding_bottom {
                self.content.height += self.padding_bottom;
                self.padding_bottom = padding_bottom;
                self.content.height -= self.padding_bottom;
                self.update[10] = true;
            }
        }
        if let Some(padding_left) = padding_left {
            if 0.0 < padding_left && self.padding_left != padding_left {
                self.content.width += self.padding_left;
                self.padding_left = padding_left;
                self.content.width -= self.padding_left;
                self.update[11] = true;
            }
        }
        if let Some(text) = &mut self.text && self.update[8] && self.update[9] && self.update[10] && self.update[11] {
            text.set_width(self.content.width)?;
            let text_height = text.get_height();
            text.set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top + (self.content.height - text_height) / 2.0))
        }
        Ok(())
    }

    pub fn set_content_width(&mut self, content_width: f32) -> Result<(), errors::Error> {
        if 0.0 < content_width && self.content.width != content_width {
            self.content.width = content_width;
            self.width = self.border_left.size + self.padding_left + self.content.width + self.padding_right + self.border_right.size;
            if let Some(text) = &mut self.text {
                text.set_width(self.content.width)?;
                let text_height = text.get_height();
                text.set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top + (self.content.height - text_height) / 2.0))
            }
            self.update[2] = true;
        }
        Ok(())
    }

    pub fn set_content_height(&mut self, content_height: f32) {
        // 텍스트 오브젝트가 아닌 경우에만 컨텐트의 높이를 업데이트 한다
        if self.tag != ui::Tag::Text && 0.0 < content_height && self.content.height != content_height {
            self.content.height = content_height;
            self.height = self.border_top.size + self.padding_top + self.content.height + self.padding_bottom + self.border_bottom.size;
            if let Some(text) = &mut self.text {
                let text_height = text.get_height();
                text.set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top + (self.content.height - text_height) / 2.0))
            }
            self.update[3] = true;
        }
    }

    pub fn set_border_color(&mut self, border_top_color: Option<ui::Color>, border_right_color: Option<ui::Color>, border_bottom_color: Option<ui::Color>, border_left_color: Option<ui::Color>) {
        if let Some(border_top_color) = border_top_color {
            if self.border_top.color != border_top_color {
                self.border_top.color = border_top_color;
                self.update[12] = true;
            }
        }
        if let Some(border_right_color) = border_right_color {
            if self.border_right.color != border_right_color {
                self.border_right.color = border_right_color;
                self.update[13] = true;
            }
        }
        if let Some(border_bottom_color) = border_bottom_color {
            if self.border_bottom.color != border_bottom_color {
                self.border_bottom.color = border_bottom_color;
                self.update[14] = true;
            }
        }
        if let Some(border_left_color) = border_left_color {
            if self.border_left.color != border_left_color {
                self.border_left.color = border_left_color;
                self.update[15] = true;
            }
        }
    }

    pub fn set_background_color(&mut self, background_color: ui::Color) {
        if self.background_color != background_color {
            self.background_color = background_color;
            self.update[16] = true;
        }
    }

    pub fn set_foreground_color(&mut self, foreground_color: ui::Color) {
        if let Some(text) = &mut self.text && self.foreground_color != foreground_color {
            text.set_color_all(foreground_color);
        }
    }

    pub fn set_text_content(&mut self, content: Vec<(char, f32, ui::Color, Rc<RefCell<ui::font::Font<'a>>>)>) -> Result<(), errors::Error> {
        let text_height;
        if let Some(text) = &mut self.text {
            // 텍스트가 이미 존재한다면 초기화라고 내용을 설정한다
            text.clear_content();
            text.set_content(content)?;
        } else {
            // 텍스트가 존재하지 않는다면 텍스트를 생성한다
            let align_type = match self.tag {
                ui::Tag::Text => ui::AlignType::Left,
                _ => ui::AlignType::Center,
            };
            let mut text = ui::text::Text::create(self.width, content, align_type, self.ratio)?;
            text.set_base_pos(Some(self.global_pos.0), Some(self.global_pos.1));
            self.text = Some(text);
        }
        self.text.as_mut().unwrap().scan_lines();
        text_height = self.text.as_ref().unwrap().get_height();
        // 오브젝트 태그가 텍스트라면 컨텐츠의 높이를 텍스트에 맞춘다
        if self.tag == ui::Tag::Text {
            self.content.height = text_height;
            self.height = self.border_top.size + self.padding_top + self.content.height + self.padding_bottom + self.border_bottom.size;
            self.update[3] = true;
            self.text.as_mut().unwrap().set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top));
        } else {
            self.text.as_mut().unwrap().set_local_pos(Some(self.border_left.size + self.padding_left), Some(self.border_top.size + self.padding_top + (self.content.height - text_height) / 2.0));
        }
        // 텍스트를 배치한다
        self.text.as_mut().unwrap().arrange_content()?;
        Ok(())
    }

    pub fn set_text_align_type(&mut self, align_type: ui::AlignType) -> Result<(), errors::Error> {
        if let Some(text) = &mut self.text {
            text.set_align_type(align_type)?;
        }
        Ok(())
    }

    pub fn set_shader_type(&mut self, shader_type: ShaderType) {
        if self.shader_type != shader_type {
            match shader_type {
                ShaderType::Color => {
                    self.content.vao.bind();
                    unsafe {
                        gl::DisableVertexAttribArray(2);
                    }
                }
                _ => self.content.vao.set(2, 2, gl::FLOAT, gl::FALSE, (size_of::<f32>() * 9) as i32, (size_of::<f32>() * 7) as *const _),
            }
            self.shader_type = shader_type;
        }
    }

    pub fn set_texture(&mut self, image: &image::Image) {
        self.tbo.set_texture(image);
    }

    pub fn set_mouse_unclick_callback<F>(&mut self, mouse_unclick_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_unclick_callback = Rc::new(RefCell::new(mouse_unclick_callback));
    }

    pub fn set_mouse_on_callback<F>(&mut self, mouse_on_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_on_callback = Rc::new(RefCell::new(mouse_on_callback));
    }

    pub fn set_mouse_off_callback<F>(&mut self, mouse_off_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_off_callback = Rc::new(RefCell::new(mouse_off_callback));
    }

    pub fn set_mouse_down_callback<F>(&mut self, mouse_down_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_down_callback = Rc::new(RefCell::new(mouse_down_callback));
    }

    pub fn set_mouse_up_callback<F>(&mut self, mouse_up_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_up_callback = Rc::new(RefCell::new(mouse_up_callback));
    }

    pub fn set_focused_callback<F>(&mut self, focused_callback: F) where F: FnMut(&mut Self) + 'static {
        self.focused_callback = Rc::new(RefCell::new(focused_callback));
    }

    pub fn set_unfocused_callback<F>(&mut self, unfocused_callback: F) where F: FnMut(&mut Self) + 'static {
        self.unfocused_callback = Rc::new(RefCell::new(unfocused_callback));
    }

    fn update(&mut self) {
        // [ratio_width, ratio_height, width, height, border_top_size, border_right_size, border_bottom_size, border_left_size, padding_top, padding_right, padding_bottom, padding_left, border_top_color, border_right_color, border_bottom_color, border_left_color, content_color]
        if self.update[0] || self.update[2] {
            self.border_top.vertices[7] = -1.0 + self.width * self.ratio.0;
            self.border_right.vertices[7] = -1.0 + self.width * self.ratio.0;
            self.border_right.vertices[21] = -1.0 + self.width * self.ratio.0;
            self.border_bottom.vertices[21] = -1.0 + self.width * self.ratio.0;
        }
        if self.update[1] || self.update[3] {
            self.border_right.vertices[22] = 1.0 - self.height * self.ratio.1;
            self.border_bottom.vertices[15] = 1.0 - self.height * self.ratio.1;
            self.border_bottom.vertices[22] = 1.0 - self.height * self.ratio.1;
            self.border_left.vertices[15] = 1.0 - self.height * self.ratio.1;
        }
        if self.update[1] || self.update[4] {
            self.border_top.vertices[15] = 1.0 - self.border_top.size * self.ratio.1;
            self.border_top.vertices[22] = 1.0 - self.border_top.size * self.ratio.1;
            self.border_right.vertices[1] = 1.0 - self.border_top.size * self.ratio.1;
            self.border_left.vertices[8] = 1.0 - self.border_top.size * self.ratio.1;
        }
        if self.update[0] || self.update[2] || self.update[5] {
            self.border_top.vertices[21] = -1.0 + (self.width - self.border_right.size) * self.ratio.0;
            self.border_right.vertices[0] = -1.0 + (self.width - self.border_right.size) * self.ratio.0;
            self.border_right.vertices[14] = -1.0 + (self.width - self.border_right.size) * self.ratio.0;
            self.border_bottom.vertices[7] = -1.0 + (self.width - self.border_right.size) * self.ratio.0;
        }
        if self.update[1] || self.update[3] || self.update[6] {
            self.border_right.vertices[15] = 1.0 - (self.height - self.border_bottom.size) * self.ratio.1;
            self.border_bottom.vertices[1] = 1.0 - (self.height - self.border_bottom.size) * self.ratio.1;
            self.border_bottom.vertices[8] = 1.0 - (self.height - self.border_bottom.size) * self.ratio.1;
            self.border_left.vertices[22] = 1.0 - (self.height - self.border_bottom.size) * self.ratio.1;
        }
        if self.update[0] || self.update[7] {
            self.border_top.vertices[14] = -1.0 + self.border_left.size * self.ratio.0;
            self.border_bottom.vertices[0] = -1.0 + self.border_left.size * self.ratio.0;
            self.border_left.vertices[7] = -1.0 + self.border_left.size * self.ratio.0;
            self.border_left.vertices[21] = -1.0 + self.border_left.size * self.ratio.0;
        }
        if self.update[1] || self.update[4] || self.update[8] {
            self.content.vertices[1] = 1.0 - (self.border_top.size + self.padding_top) * self.ratio.1;
            self.content.vertices[10] = 1.0 - (self.border_top.size + self.padding_top) * self.ratio.1;
        }
        if self.update[0] || self.update[2] || self.update[5] || self.update[9] {
            self.content.vertices[9] = -1.0 + (self.width - (self.border_right.size + self.padding_right)) * self.ratio.0;
            self.content.vertices[27] = -1.0 + (self.width - (self.border_right.size + self.padding_right)) * self.ratio.0;
        }
        if self.update[1] || self.update[3] || self.update[6] || self.update[10] {
            self.content.vertices[19] = 1.0 - (self.height - (self.border_bottom.size + self.padding_bottom)) * self.ratio.1;
            self.content.vertices[28] = 1.0 - (self.height - (self.border_bottom.size + self.padding_bottom)) * self.ratio.1;
        }
        if self.update[0] || self.update[7] || self.update[11] {
            self.content.vertices[0] = -1.0 + (self.border_left.size + self.padding_left) * self.ratio.0;
            self.content.vertices[18] = -1.0 + (self.border_left.size + self.padding_left) * self.ratio.0;
        }
        if self.update[12] {
            for i in 0..4 {
                self.border_top.vertices[i * 7 + 3] = self.border_top.color.r;
                self.border_top.vertices[i * 7 + 4] = self.border_top.color.g;
                self.border_top.vertices[i * 7 + 5] = self.border_top.color.b;
                self.border_top.vertices[i * 7 + 6] = self.border_top.color.a;
            }
        }
        if self.update[13] {
            for i in 0..4 {
                self.border_right.vertices[i * 7 + 3] = self.border_right.color.r;
                self.border_right.vertices[i * 7 + 4] = self.border_right.color.g;
                self.border_right.vertices[i * 7 + 5] = self.border_right.color.b;
                self.border_right.vertices[i * 7 + 6] = self.border_right.color.a;
            }
        }
        if self.update[14] {
            for i in 0..4 {
                self.border_bottom.vertices[i * 7 + 3] = self.border_bottom.color.r;
                self.border_bottom.vertices[i * 7 + 4] = self.border_bottom.color.g;
                self.border_bottom.vertices[i * 7 + 5] = self.border_bottom.color.b;
                self.border_bottom.vertices[i * 7 + 6] = self.border_bottom.color.a;
            }
        }
        if self.update[15] {
            for i in 0..4 {
                self.border_left.vertices[i * 7 + 3] = self.border_left.color.r;
                self.border_left.vertices[i * 7 + 4] = self.border_left.color.g;
                self.border_left.vertices[i * 7 + 5] = self.border_left.color.b;
                self.border_left.vertices[i * 7 + 6] = self.border_left.color.a;
            }
        }
        if self.update[16] {
            for i in 0..4 {
                self.content.vertices[9 * i + 3] = self.background_color.r;
                self.content.vertices[9 * i + 4] = self.background_color.g;
                self.content.vertices[9 * i + 5] = self.background_color.b;
                self.content.vertices[9 * i + 6] = self.background_color.a;
            }
        }
        if self.update[0] || self.update[1] || self.update[2] || self.update[4] || self.update[5] || self.update[7] || self.update[12] {
            self.border_top.vao.bind();
            self.border_top.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.border_top.vertices).cast_signed(), self.border_top.vertices.as_ptr().cast(), gl::STATIC_DRAW);
        }
        if self.update[0] || self.update[1] || self.update[2] || self.update[3] || self.update[4] || self.update[5] || self.update[6] || self.update[13] {
            self.border_right.vao.bind();
            self.border_right.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.border_right.vertices).cast_signed(), self.border_right.vertices.as_ptr().cast(), gl::STATIC_DRAW);
        }
        if self.update[0] || self.update[1] || self.update[2] || self.update[3] || self.update[5] || self.update[6] || self.update[7] || self.update[14] {
            self.border_bottom.vao.bind();
            self.border_bottom.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.border_bottom.vertices).cast_signed(), self.border_bottom.vertices.as_ptr().cast(), gl::STATIC_DRAW);
        }
        if self.update[0] || self.update[1] || self.update[3] || self.update[4] || self.update[6] || self.update[7] || self.update[15] {
            self.border_left.vao.bind();
            self.border_left.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.border_left.vertices).cast_signed(), self.border_left.vertices.as_ptr().cast(), gl::STATIC_DRAW);
        }
        if self.update[0] || self.update[1] || self.update[2] || self.update[3] || self.update[4] || self.update[5] || self.update[6] || self.update[7] || self.update[8] || self.update[9] || self.update[10] || self.update[11] || self.update[16] {
            self.content.vao.bind();
            self.content.vbo.set(gl::ARRAY_BUFFER, size_of_val(&self.content.vertices).cast_signed(), self.content.vertices.as_ptr().cast(), gl::STATIC_DRAW);
        }
        for update in &mut self.update {
            *update = false;
        }
    }
}