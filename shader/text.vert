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

#version 330 core

layout (location = 0) in vec3 position; // vao의 0번 속성으로 자동 할당
layout (location = 1) in vec4 color; // vao의 1번 속성으로 자동 할당
layout (location = 2) in vec2 texture_coord; // vao의 2번 속성으로 자동 할당

uniform mat4 transform;

out vec4 vertex_color; // fragment shader로 넘어갈 색상 값
out vec2 vertex_texture_coord; // fragment shader로 넘어갈 텍스쳐 좌표 값

void main() {
    gl_Position = transform * vec4(position, 1.0); // 정점 출력 위치 값을 생성
    vertex_color = color;
    vertex_texture_coord = texture_coord;
}