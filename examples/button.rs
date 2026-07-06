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

mod errors;

use glfw::Context;
use imgui::Ui;

const WINDOW_NAME: &'static str = "Immediate Mode GUI: Button";
const WINDOW_WIDTH: u32 = 1280;
const WINDOW_HEIGHT: u32 = 720;

fn main() -> errors::Result<(), errors::Error> {
    inner_main().into()
}

fn inner_main() -> Result<(), errors::Error> {
    // Initialize glfw
    log::info!("Initialize glfw");
    let mut glfw = glfw::init_no_callbacks()?; // From 트레이트 구현으로 errors::Error 타입으로 변환된다
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));
    glfw.window_hint(glfw::WindowHint::CenterCursor(true));
    glfw.window_hint(glfw::WindowHint::Samples(Some(4))); // 다중샘플링을 위해서 샘플 버퍼의 수를 4개로 증가시킨다

    // resource
    let close_image = imgui::Image::create("resources/icons/close.png")?;
    log::info!("Loaded image file \"resources/icons/close.png\" ({} x {}, {} channels)", close_image.get_width(), close_image.get_height(), close_image.get_channel_count());

    // Create GLFW window
    log::info!("Create GLFW window");
    let (mut window, events) = glfw.create_window(WINDOW_WIDTH, WINDOW_HEIGHT, WINDOW_NAME, glfw::WindowMode::Windowed).ok_or(errors::Error::CreateWindowError)?;
    window.set_framebuffer_size_polling(true);
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_mouse_button_polling(true);
    window.make_current();
    // glfw.set_swap_interval(glfw::SwapInterval::Sync(0)); // 버퍼를 교체할 때, 그래픽 드라이버가 수직동기화를 기다리지 않도록 요청한다
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1)); // 버퍼를 교체할 때, 그래픽 드라이버가 수직동기화를 1번의 주기로 기다리도록 요청한다

    // Load OpenGL functions
    log::info!("Load OpenGL functions");
    gl::load_with(|procname| window.get_proc_address(procname).map(|proc_address| proc_address as *const _).unwrap_or(std::ptr::null()));
    unsafe {
        let gl_version = imgui::c_str_to_string(gl::GetString(gl::VERSION).cast()).ok_or(errors::Error::GLLoadFuncError)?;
        log::info!("Loaded OpenGL {}", gl_version);
        gl::Viewport(0, 0, WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32); // State-setting function
        gl::ClearColor(0.125, 0.125, 0.125, 1.0); // State-setting function
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        gl::Enable(gl::BLEND);
        gl::Enable(gl::MULTISAMPLE); // 다중샘플링을 활성화한다
    }

    let mut context = imgui::Context::create(&mut window);
    let button_ui = imgui::Group::create("button", imgui::Tag::Object, context.get_scale(), context.get_ratio())?;
    button_ui.borrow_mut().set_local_pos(Some(256.0), Some(256.0));
    let background = imgui::Object::create("background", imgui::Tag::Object, 512.0, 256.0, context.get_scale(), context.get_ratio())?;
    background.borrow_mut().set_background_color(imgui::Color::from_u8(160, 64, 64, 255));
    let background_clone = background.clone();
    button_ui.borrow_mut().set_mouse_off_callback(move |_| { background_clone.borrow_mut().set_background_color(imgui::Color::from_u8(160, 64, 64, 255)); });
    let background_clone = background.clone();
    button_ui.borrow_mut().set_mouse_on_callback(move |_| { background_clone.borrow_mut().set_background_color(imgui::Color::from_u8(160, 32, 32, 255)); });
    let background_clone = background.clone();
    button_ui.borrow_mut().set_mouse_down_callback(move |_| { background_clone.borrow_mut().set_background_color(imgui::Color::from_u8(128, 32, 32, 255)); });
    let background_clone = background.clone();
    button_ui.borrow_mut().set_mouse_up_callback(move |_| { background_clone.borrow_mut().set_background_color(imgui::Color::from_u8(160, 32, 32, 255)); });
    button_ui.borrow_mut().set_mouse_click_callback(move |_| log::debug!("Click!"));
    let texture = imgui::Object::create("texture", imgui::Tag::Object, 128.0, 128.0, context.get_scale(), context.get_ratio())?;
    texture.borrow_mut().set_background_color(imgui::Color::from_u8(255, 255, 255, 255));
    texture.borrow_mut().set_shader_type(imgui::ShaderType::Mix);
    texture.borrow_mut().set_texture(&close_image);
    texture.borrow_mut().set_local_pos(Some(192.0), Some(64.0));
    button_ui.borrow_mut().add_object(background.clone());
    button_ui.borrow_mut().add_object(texture.clone());
    context.add_object(button_ui);

    // Start main loop
    log::info!("Start main loop");
    while !window.should_close() {
        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            handle_window_event(&mut window, &event);
            context.handle_window_event(&event);
        }
        unsafe {
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT); // State-using function
        }
        context.render(&mut window);
        window.swap_buffers();
    }

    Ok(())
}

fn handle_window_event(window: &mut glfw::Window, event: &glfw::WindowEvent) {
    match event {
        glfw::WindowEvent::FramebufferSize(width, height) => {
            frame_buffer_size_callback(*width, *height);
        }
        glfw::WindowEvent::Key(key, scancode, action, modifiers) => {
            key_callback(window, *key, *scancode, *action, *modifiers);
        }
        glfw::WindowEvent::CursorPos(x, y) => {
            cursor_pos_callback(*x, *y);
        }
        glfw::WindowEvent::MouseButton(mouse_button, action, modifiers) => {
            mouse_button_callback(*mouse_button, *action, *modifiers);
        }
        _ => {},
    }
}

fn frame_buffer_size_callback(width: i32, height: i32) {
    log::info!("FramebufferSize changed: {} x {}", width, height);
    unsafe {
        gl::Viewport(0, 0, width, height); // State-setting function
    }
}

fn key_callback(window: &mut glfw::Window, key: glfw::Key, scancode: glfw::Scancode, action: glfw::Action, modifiers: glfw::Modifiers) {
    log::info!("key: {}, scancode: {}, action: {}, mods: {}{}{}",
        key as usize, scancode,
        match action {
            glfw::Action::Press => "Press",
            glfw::Action::Release => "Release",
            glfw::Action::Repeat => "Repeat",
        },
        if modifiers.contains(glfw::Modifiers::Control) { "C" } else { "-" },
        if modifiers.contains(glfw::Modifiers::Shift) { "S" } else { "-" },
        if modifiers.contains(glfw::Modifiers::Alt) { "A" } else { "-" },
    );

    if (key == glfw::Key::Escape) && (action == glfw::Action::Press) {
        window.set_should_close(true);
    }
}

fn cursor_pos_callback(x: f64, y: f64) {
    log::info!("CursurPosition changed: {} x {}", x, y);
}

fn mouse_button_callback(mouse_button: glfw::MouseButton, action: glfw::Action, modifiers: glfw::Modifiers) {
    log::info!("mouse: {}, action: {}, mods: {}{}{}",
    mouse_button as usize,
    match action {
        glfw::Action::Press => "Press",
        glfw::Action::Release => "Release",
        glfw::Action::Repeat => "Repeat",
    },
    if modifiers.contains(glfw::Modifiers::Control) { "C" } else { "-" },
    if modifiers.contains(glfw::Modifiers::Shift) { "S" } else { "-" },
    if modifiers.contains(glfw::Modifiers::Alt) { "A" } else { "-" },
    );
}