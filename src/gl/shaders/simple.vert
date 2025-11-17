#version 150

#include "frag_data.glsl"

in vec3 position;
in vec3 normal;
in vec2 tex_coord;

out FragData frag_data;

layout(std140) uniform ubo {
    mat4 model;
    mat4 view;
    mat4 proj;
};

void main() {
    gl_Position = proj * view * model * vec4(position, 1.0);
    frag_data.tex_coord = tex_coord;
    frag_data.normal = normal;
}