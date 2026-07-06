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

pub mod font;
pub mod text;
pub mod object;
pub mod group;
pub mod context;

pub trait Ui {
    fn get_tag(&self) -> Tag;
    fn get_ratio(&self) -> (f32, f32);
    fn get_local_pos(&self) -> (f32, f32);
    fn get_global_pos(&self) -> (f32, f32);
    fn set_ratio(&mut self, ratio_x: Option<f32>, ratio_y: Option<f32>);
    fn set_width(&mut self, width: f32);
    fn set_height(&mut self, height: f32);
    fn set_local_pos(&mut self, x: Option<f32>, y: Option<f32>);
    fn set_base_pos(&mut self, x: Option<f32>, y: Option<f32>);
    fn set_global_pos(&mut self, x: Option<f32>, y: Option<f32>);
    fn render(&mut self);
    fn is_moving(&self) -> bool;
    fn is_sizing(&self) -> [bool; 4];
    fn is_closed(&self) -> bool;
    fn set_moving(&mut self, moving: bool);
    fn set_sizing(&mut self, sizing: [bool; 4]);
    fn is_cursor_on(&self, x: f32, y: f32) -> bool;
    fn cursor_pos_callback(&mut self, x: f32, y: f32);
    fn mouse_unclick_callback(&mut self);
    fn mouse_on_callback(&mut self);
    fn mouse_off_callback(&mut self);
    fn mouse_down_callback(&mut self);
    fn mouse_up_callback(&mut self);
    fn focused_callback(&mut self);
    fn unfocused_callback(&mut self);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tag {
    Object,
    Text,
    Group,
    VerticalScrollbar,
    Window,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Palette {
    Red,
    Green,
    Blue,
    Yellow,
    Cyan,
    Magenta,
    White,
    Black,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color {
    palette: Option<Palette>,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Color {
    pub fn from(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { palette: None, r, g, b, a }
    }
    pub fn from_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { palette: None, r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: a as f32 / 255.0 }
    }
    pub fn from_palette(palette: Palette) -> Self {
        match palette {
            Palette::Red => Self { palette: Some(palette), r: 1.0, g: 0.0, b: 0.0, a: 1.0 },
            Palette::Green => Self { palette: Some(palette), r: 0.0, g: 1.0, b: 0.0, a: 1.0 },
            Palette::Blue => Self { palette: Some(palette), r: 0.0, g: 0.0, b: 1.0, a: 1.0 },
            Palette::Yellow => Self { palette: Some(palette), r: 1.0, g: 1.0, b: 0.0, a: 1.0 },
            Palette::Cyan => Self { palette: Some(palette), r: 0.0, g: 1.0, b: 1.0, a: 1.0 },
            Palette::Magenta => Self { palette: Some(palette), r: 1.0, g: 0.0, b: 1.0, a: 1.0 },
            Palette::White => Self { palette: Some(palette), r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            Palette::Black => Self { palette: Some(palette), r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AlignType {
    Left,
    Center,
    Right,
}