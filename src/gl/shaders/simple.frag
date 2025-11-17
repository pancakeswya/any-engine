#version 150

#include "frag_data.glsl"

out vec4 frag_color;
in FragData frag_data;
uniform sampler2D tex_sampler;

void main() {
    if (frag_data.normal.x > 100000000.0) {
        return;
    }
    frag_color = texture(tex_sampler, frag_data.tex_coord);
}