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

use std::{rc::Rc, cell::RefCell};
use glfw::Context as OtherContext;
use crate::ui;

pub struct Context {
    // objects
    objects: Vec<Rc<RefCell<dyn ui::Ui>>>,
    cursor_object: Option<usize>,
    prev_cursor_object: Option<usize>,
    focused_object: Option<usize>,
    prev_focused_object: Option<usize>,

    // events
    frame_buffer_size: (f32, f32),
    ratio: (f32, f32),
    scale: (f32, f32),
    cursor_pos: (f32, f32),
}

impl Context {
    pub fn create(window: &glfw::Window) -> Self {
        let frame_buffer_size = window.get_framebuffer_size();
        let scale = window.get_content_scale();
        log::info!("scaleX: {}, scaleY: {}", scale.0, scale.1);
        Self { objects: Vec::new(), cursor_object: None, prev_cursor_object: None, focused_object: None, prev_focused_object: None, scale, frame_buffer_size: (frame_buffer_size.0 as f32, frame_buffer_size.1 as f32), ratio: (2.0 / frame_buffer_size.0 as f32, 2.0 / frame_buffer_size.1 as f32), cursor_pos: (0.0, 0.0) }
    }

    pub fn add_object(&mut self, object: Rc::<RefCell<dyn ui::Ui>>) {
        self.objects.push(object);
    }

    pub fn get_frame_buffer_size(&self) -> (f32, f32) {
        self.frame_buffer_size
    }

    pub fn get_ratio(&self) -> (f32, f32) {
        self.ratio
    }

    pub fn get_scale(&self) -> (f32, f32) {
        self.scale
    }

    pub fn render(&mut self, window: &mut glfw::Window) {
        // 닫혀야 하는 오브젝트의 번호를 저장한다
        let mut indices = Vec::new();
        for (index, object) in self.objects.iter().enumerate() {
            if object.borrow().is_closed() {
                indices.push(index);
            }
        }
        // 닫혀야 하는 오브젝트가 있다면 닫고 커서 이벤트를 새로고침 한다
        if 0 < indices.len() {
            for index in indices {
                self.objects.remove(index);
                if self.prev_cursor_object == Some(index) {
                    self.prev_cursor_object = None;
                }
            }
            self.cursor_pos_callback(self.cursor_pos.0, self.cursor_pos.1);
        }
        // 렌더링할 창을 선택한다
        window.make_current();
        // 깊이 테스트 없이 뒤에 있는 오브젝트부터 렌더링 한다
        unsafe {
            gl::Disable(gl::DEPTH_TEST);
        }
        for mut object in self.objects.iter().map(|w|{ w.borrow_mut() }) {
            object.render();
        }
    }

    pub fn handle_window_event(&mut self, event: &glfw::WindowEvent) {
        match event {
            glfw::WindowEvent::FramebufferSize(width, height) => {
                self.frame_buffer_size_callback(*width as f32, *height as f32);
            }
            glfw::WindowEvent::CursorPos(x, y) => {
                self.cursor_pos_callback(*x as f32, *y as f32);
            }
            glfw::WindowEvent::MouseButton(mouse_button, action, _modifiers) => {
                if *mouse_button == glfw::MouseButtonLeft {
                    match action {
                        glfw::Action::Press => self.mouse_down_callback(),
                        glfw::Action::Release => self.mouse_up_callback(),
                        _ => {},
                    }
                }
            }
            _ => {},
        }
    }

    fn cursor_pos_callback(&mut self, cursor_pos_x: f32, cursor_pos_y: f32) {
        // 커스텀 이벤트 함수
        // 이동 중이거나 크기 조정 중인 오브젝트가 있다면 그 오브젝트에만 커서 이벤트를 전달한다
        if let Some(focused_object) = self.focused_object {
            let mut focused_object = self.objects[focused_object].borrow_mut();
            if focused_object.is_moving() || focused_object.is_sizing()[0] || focused_object.is_sizing()[1] || focused_object.is_sizing()[2] || focused_object.is_sizing()[3] {
                focused_object.cursor_pos_callback(cursor_pos_x, cursor_pos_y);
                return;
            }
        }
        // 기본 이벤트 함수
        // 현재 커서 오브젝트을 초기화
        self.cursor_object = None;
        // 어떤 오브젝트가 마우스 커서 아래에 있는지 탐색하고 맨 위의 오브젝트에 커서 이벤트를 전파한다
        for (index, object) in self.objects.iter().enumerate().rev() {
            if object.borrow().is_cursor_on(cursor_pos_x, cursor_pos_y) {
                self.cursor_object = Some(index);
                object.borrow_mut().cursor_pos_callback(cursor_pos_x, cursor_pos_y);
                break;
            }
        }
        // 현재 커서 오브젝트가 이전과 다르다면 이전 커서 오브젝트와 새로운 커서 오브젝트의 이벤트 함수를 호출한다
        if self.cursor_object != self.prev_cursor_object {
            if let Some(cursor_object) = self.cursor_object {
                // 현재 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[cursor_object].borrow_mut().mouse_on_callback();
            }
            if let Some(prev_cursor_object) = self.prev_cursor_object {
                // 이전 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[prev_cursor_object].borrow_mut().mouse_off_callback();
            }
        }
        self.prev_cursor_object = self.cursor_object;
        self.cursor_pos = (cursor_pos_x, cursor_pos_y);
    }

    fn mouse_down_callback(&mut self) {
        // 커스텀 이벤트 함수
        if let Some(index) = self.cursor_object {
            // 현재 커서 오브젝트가 맨 앞이 아니면 맨 앞으로 가져온다
            self.move_object_to_front(index);
        }
        // 기본 이벤트 함수
        // 마우스 커서가 어떤 오브젝트 위에 있다면
        if let Some(index) = self.cursor_object {
            // 현재 커서 하위 오브젝트에 이벤트를 전파한다
            self.objects[index].borrow_mut().mouse_down_callback();
            self.focused_object = self.cursor_object;
        } else {
            self.focused_object = None;
        }
        // 현재 포커스된 오브젝트가 이전과 다르다면 이전 포커스된 오브젝트와 새로운 포커스된 오브젝트의 이벤트 함수를 호출한다
        if self.focused_object != self.prev_focused_object {
            if let Some(focused_object) = self.focused_object {
                // 현재 포커스된 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[focused_object].borrow_mut().focused_callback();
            }
            if let Some(prev_focused_object) = self.prev_focused_object {
                // 이전 포커스된 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[prev_focused_object].borrow_mut().unfocused_callback();
            }
        }
        self.prev_focused_object = self.focused_object;
    }

    fn mouse_up_callback(&mut self) {
        // 커스텀 이벤트 함수
        // 마우스 버튼을 떼면 창 이동과 크기 조정과 누른 상태을 비활성한다
        if let Some(focused_object) = self.focused_object {
            self.objects[focused_object].borrow_mut().set_moving(false);
            self.objects[focused_object].borrow_mut().set_sizing([false; 4]);
        }
        // 기본 이벤트 함수
        // 현재 커서 오브젝트을 초기화
        self.cursor_object = None;
        // 어떤 오브젝트가 마우스 커서 아래에 있는지 탐색한다
        for (index, object) in self.objects.iter().enumerate().rev() {
            if object.borrow().is_cursor_on(self.cursor_pos.0, self.cursor_pos.1) {
                self.cursor_object = Some(index);
                break;
            }
        }
        // 마우스 커서가 어떤 오브젝트 위에 있다면
        if let Some(cursor_object_index) = self.cursor_object {
            // 현재 커서 하위 오브젝트에 이벤트를 전파한다
            self.objects[cursor_object_index].borrow_mut().mouse_up_callback();
            // 마우스 커서 오브젝트를 제외한 모든 오브젝트에 관련 이벤트를 전달한다
            for (index, object) in self.objects.iter().enumerate() {
                if cursor_object_index == index {
                    continue;
                }
                object.borrow_mut().mouse_unclick_callback();
            }
        } else {
            // 모든 오브젝트에 관련 이벤트를 전달한다
            for object in self.objects.iter() {
                object.borrow_mut().mouse_unclick_callback();
            }
        }
    }

    fn frame_buffer_size_callback(&mut self, frame_buffer_size_x: f32, frame_buffer_size_y: f32) {
        let ratio_x: Option<f32>;
        let ratio_y: Option<f32>;
        if self.frame_buffer_size.0 != frame_buffer_size_x {
            self.frame_buffer_size.0 = frame_buffer_size_x;
            self.ratio.0 = 2.0 / frame_buffer_size_x;
            ratio_x = Some(self.ratio.0);
        } else {
            ratio_x = None;
        }
        if self.frame_buffer_size.1 != frame_buffer_size_y {
            self.frame_buffer_size.1 = frame_buffer_size_y;
            self.ratio.1 = 2.0 / frame_buffer_size_y;
            ratio_y = Some(self.ratio.1);
        } else {
            ratio_y = None;
        }
        for mut object in self.objects.iter().map(|w|{ w.borrow_mut() }) {
            object.set_ratio(ratio_x, ratio_y);
        }
    }

    fn move_object_to_front(&mut self, index: usize) {
        if index < self.objects.len() - 1 {
            let front_object = self.objects.remove(index);
            self.objects.push(front_object);
            self.cursor_object = Some(self.objects.len() - 1);
            self.prev_cursor_object = self.cursor_object;
            self.prev_focused_object = Some(self.objects.len() - 2);
        }
    }
}