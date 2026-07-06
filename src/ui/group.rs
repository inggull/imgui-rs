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
use crate::{errors, ui};

pub struct Group {
    // property
    tag: ui::Tag,
    name: String,
    ratio: (f32, f32),
    width: f32,
    height: f32,
    base_pos: (f32, f32),
    local_pos: (f32, f32),
    global_pos: (f32, f32),

    // objects
    objects: Vec<Rc<RefCell<dyn ui::Ui>>>,
    cursor_object: Option<usize>,
    prev_cursor_object: Option<usize>,
    focused_object: Option<usize>,
    prev_focused_object: Option<usize>,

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
    mouse_click_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    mouse_unclick_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    focused_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
    unfocused_callback: Rc<RefCell<dyn FnMut(&mut Self)>>,
}

impl ui::Ui for Group {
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
        }
        if let Some(ratio_y) = ratio_y {
            self.ratio.1 = ratio_y;
        }
        for object in &self.objects {
            object.borrow_mut().set_ratio(ratio_x, ratio_y);
        }
    }

    fn set_width(&mut self, width: f32) {
        if self.width != width {
            self.width = width;
        }
    }

    fn set_height(&mut self, height: f32) {
        if self.height != height {
            self.height = height;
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
        for object in &self.objects {
            object.borrow_mut().set_base_pos(global_pos_x, global_pos_y);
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
        for object in &self.objects {
            object.borrow_mut().set_base_pos(global_pos_x, global_pos_y);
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
        for object in &self.objects {
            object.borrow_mut().set_base_pos(x, y);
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
        for object in &self.objects {
            object.borrow_mut().render();
        }
    }

    fn is_cursor_on(&self, cursor_pos_x: f32, cursor_pos_y: f32) -> bool {
        // 모든 하위 오브젝트와 자신의 영역을 탐색한다
        for object in self.objects.iter().rev() {
            if object.borrow().is_cursor_on(cursor_pos_x, cursor_pos_y) {
                return true
            }
        }
        if self.global_pos.0 <= cursor_pos_x && cursor_pos_x < self.global_pos.0 + self.width && self.global_pos.1 <= cursor_pos_y && cursor_pos_y < self.global_pos.1 + self.height {
            return true;
        }
        false
    }

    fn cursor_pos_callback(&mut self, cursor_pos_x: f32, cursor_pos_y: f32) {
        // 기본 이벤트 함수
        // 현재 커서 오브젝트을 초기화
        self.cursor_object = None;
        // 어떤 오브젝트가 마우스 커서 아래에 있는지 탐색하고, 맨 위의 오브젝트에 커서 이벤트를 전파한다
        for (object_index, object) in self.objects.iter().enumerate().rev() {
            if object.borrow().is_cursor_on(cursor_pos_x, cursor_pos_y) {
                self.cursor_object = Some(object_index);
                object.borrow_mut().cursor_pos_callback(cursor_pos_x, cursor_pos_y);
                break;
            }
        }
        // 현재 커서 오브젝트가 이전과 다르다면, 이전 커서 오브젝트와 새로운 커서 오브젝트의 이벤트 함수를 호출한다
        if self.cursor_object != self.prev_cursor_object {
            if let Some(cursor_object_index) = self.cursor_object {
                // 현재 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[cursor_object_index].borrow_mut().mouse_on_callback();
            }
            if let Some(prev_cursor_object_index) = self.prev_cursor_object {
                // 이전 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[prev_cursor_object_index].borrow_mut().mouse_off_callback();
            }
        }
        self.prev_cursor_object = self.cursor_object;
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
        // 기본 이벤트 함수
        if let Some(prev_cursor_object_index) = self.prev_cursor_object {
            self.objects[prev_cursor_object_index].borrow_mut().mouse_off_callback();
            self.prev_cursor_object = None;
        }
    }

    fn mouse_down_callback(&mut self) {
        log::info!("{}({:?}): mouse down", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_down_callback.clone().borrow_mut())(self);
        // 기본 이벤트 함수
        self.pressed = true;
        // 마우스 커서가 어떤 오브젝트 위에 있다면
        if let Some(cursor_object_index) = self.cursor_object {
            // 현재 커서 하위 오브젝트에 이벤트를 전파한다
            self.objects[cursor_object_index].borrow_mut().mouse_down_callback();
            self.focused_object = self.cursor_object;
        } else {
            self.focused_object = None;
        }
        // 현재 포커스된 오브젝트가 이전과 다르다면 이전 포커스된 오브젝트와 새로운 포커스된 오브젝트의 이벤트 함수를 호출한다
        if self.focused_object != self.prev_focused_object {
            if let Some(focused_object_index) = self.focused_object {
                // 현재 포커스된 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[focused_object_index].borrow_mut().focused_callback();
            }
            if let Some(prev_focused_object_index) = self.prev_focused_object {
                // 이전 포커스된 커서 하위 오브젝트의 이벤트 함수를 호출한다
                self.objects[prev_focused_object_index].borrow_mut().unfocused_callback();
            }
        }
        self.prev_focused_object = self.focused_object;
    }

    fn mouse_up_callback(&mut self) {
        if self.pressed {
            self.pressed = false;
            log::info!("{}({:?}): unpressed", self.name, self.tag);
            (self.mouse_click_callback.clone().borrow_mut())(self);
        }
        log::info!("{}({:?}): mouse up", self.name, self.tag);
        // 커스텀 이벤트 함수를 호출한다
        (self.mouse_up_callback.clone().borrow_mut())(self);
        // 기본 이벤트 함수
        // 현재 커서 오브젝트을 초기화
        self.cursor_object = None;
        // 어떤 오브젝트가 마우스 커서 아래에 있는지 탐색한다
        for (object_index, object) in self.objects.iter().enumerate().rev() {
            if object.borrow().is_cursor_on(self.cursor_pos.0, self.cursor_pos.1) {
                self.cursor_object = Some(object_index);
                break;
            }
        }
        // 마우스 커서가 어떤 오브젝트 위에 있다면
        if let Some(cursor_object_index) = self.cursor_object {
            // 현재 커서 하위 오브젝트에 이벤트를 전파한다
            self.objects[cursor_object_index].borrow_mut().mouse_up_callback();
            // 마우스 커서 오브젝트를 제외한 모든 오브젝트에 관련 이벤트를 전달한다
            for (object_index, object) in self.objects.iter().enumerate() {
                if cursor_object_index == object_index {
                    continue;
                }
                object.borrow_mut().mouse_unclick_callback();
            }
        } else {
            // 모든 오브젝트에 관련 이벤트를 전달한다
            for object in &self.objects {
                object.borrow_mut().mouse_unclick_callback();
            }
        }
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

impl Group {
    pub fn create(name: &str, tag: ui::Tag, scale: (f32, f32), ratio: (f32, f32)) -> Result<Rc<RefCell<Self>>, errors::Error> {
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
        let mouse_click_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let mouse_unclick_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let focused_callback = Rc::new(RefCell::new(|_: &mut Self| {}));
        let unfocused_callback = Rc::new(RefCell::new(|_: &mut Self| {}));

        // objects
        let objects = Vec::<Rc<RefCell<dyn ui::Ui>>>::new();
        let cursor_object = None;
        let prev_cursor_object = None;
        let focused_object = None;
        let prev_focused_object = None;

        Ok(Rc::new(RefCell::new(Self { tag, name: name.to_owned(), ratio, width: 0.0, height: 0.0, base_pos: (0.0, 0.0), local_pos: (0.0, 0.0), global_pos: (0.0, 0.0), objects, cursor_object, prev_cursor_object, focused_object, prev_focused_object, moving, sizing, pressed, closed, cursor_pos, mouse_on_callback, mouse_off_callback, mouse_down_callback, mouse_up_callback, mouse_click_callback, mouse_unclick_callback, focused_callback, unfocused_callback })))
    }

    pub fn add_object(&mut self, object: Rc<RefCell<dyn ui::Ui>>) -> Rc<RefCell<dyn ui::Ui>> {
        object.borrow_mut().set_base_pos(Some(self.global_pos.0), Some(self.global_pos.1));
        self.objects.push(object.clone());
        object
    }

    pub fn get_object(&mut self, index: usize) -> Option<Rc<RefCell<dyn ui::Ui>>> {
        if index < self.objects.len() {
            Some(self.objects[index].clone())
        } else {
            None
        }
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

    pub fn set_mouse_click_callback<F>(&mut self, mouse_click_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_click_callback = Rc::new(RefCell::new(mouse_click_callback));
    }

    pub fn set_mouse_unclick_callback<F>(&mut self, mouse_unclick_callback: F) where F: FnMut(&mut Self) + 'static {
        self.mouse_unclick_callback = Rc::new(RefCell::new(mouse_unclick_callback));
    }

    pub fn set_focused_callback<F>(&mut self, focused_callback: F) where F: FnMut(&mut Self) + 'static {
        self.focused_callback = Rc::new(RefCell::new(focused_callback));
    }

    pub fn set_unfocused_callback<F>(&mut self, unfocused_callback: F) where F: FnMut(&mut Self) + 'static {
        self.unfocused_callback = Rc::new(RefCell::new(unfocused_callback));
    }

    pub fn move_object_to_front(&mut self, index: usize) {
        if index < self.objects.len() - 1 {
            let front_object = self.objects.remove(index);
            self.objects.push(front_object);
            self.cursor_object = Some(self.objects.len() - 1);
            self.prev_cursor_object = self.cursor_object;
            self.prev_focused_object = Some(self.objects.len() - 2);
        }
    }
}