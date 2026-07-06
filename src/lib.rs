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

mod common;
mod errors;
mod image;
mod gl;
mod ui;

// 라이브러리의 루트(최상위 경로)에서도 하위 모듈의 요소들을 사용할 수 있도록 해준다
pub use errors::Error;
pub use common::c_str_to_string;
pub use image::Image;
pub use ui::{Ui, Tag, Palette, Color, AlignType};
pub use ui::font::Font;
pub use ui::object::{Object, ShaderType};
pub use ui::group::Group;
pub use ui::context::Context;
