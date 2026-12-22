// Simpan dan kembalikan state GL, supaya render Minecraft tidak rusak
use glow::HasContext;
use std::num::NonZeroU32 as N;

const FLAGS: [u32; 5] = [glow::BLEND, glow::SCISSOR_TEST, glow::CULL_FACE, glow::DEPTH_TEST, glow::STENCIL_TEST];

pub unsafe fn guard(gl: &glow::Context, draw: impl FnOnce()) {
    let get = |p| gl.get_parameter_i32(p);
    let id = |p| N::new(get(p) as u32);
    let program = id(glow::CURRENT_PROGRAM);
    let vao = id(glow::VERTEX_ARRAY_BINDING);
    let array = id(glow::ARRAY_BUFFER_BINDING);
    let unpack = id(glow::PIXEL_UNPACK_BUFFER_BINDING);
    let fbo = id(glow::DRAW_FRAMEBUFFER_BINDING);
    let active = get(glow::ACTIVE_TEXTURE) as u32;
    gl.active_texture(glow::TEXTURE0);
    let tex = id(glow::TEXTURE_BINDING_2D);
    let sampler = id(glow::SAMPLER_BINDING);
    let align = get(glow::UNPACK_ALIGNMENT);
    let blend = [glow::BLEND_SRC_RGB, glow::BLEND_DST_RGB, glow::BLEND_SRC_ALPHA, glow::BLEND_DST_ALPHA].map(|p| get(p) as u32);
    let eq = [glow::BLEND_EQUATION_RGB, glow::BLEND_EQUATION_ALPHA].map(|p| get(p) as u32);
    let (mut view, mut cut) = ([0; 4], [0; 4]);
    gl.get_parameter_i32_slice(glow::VIEWPORT, &mut view);
    gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut cut);
    let mask = gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
    let flags = FLAGS.map(|f| gl.is_enabled(f));

    gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
    gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, None);
    gl.bind_sampler(0, None);
    gl.color_mask(true, true, true, true);
    gl.disable(glow::STENCIL_TEST);
    draw();

    gl.use_program(program.map(glow::NativeProgram));
    gl.bind_vertex_array(vao.map(glow::NativeVertexArray));
    gl.bind_buffer(glow::ARRAY_BUFFER, array.map(glow::NativeBuffer));
    gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, unpack.map(glow::NativeBuffer));
    gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, fbo.map(glow::NativeFramebuffer));
    gl.bind_texture(glow::TEXTURE_2D, tex.map(glow::NativeTexture));
    gl.bind_sampler(0, sampler.map(glow::NativeSampler));
    gl.active_texture(active);
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, align);
    gl.blend_func_separate(blend[0], blend[1], blend[2], blend[3]);
    gl.blend_equation_separate(eq[0], eq[1]);
    gl.viewport(view[0], view[1], view[2], view[3]);
    gl.scissor(cut[0], cut[1], cut[2], cut[3]);
    gl.color_mask(mask[0], mask[1], mask[2], mask[3]);
    for (f, on) in FLAGS.into_iter().zip(flags) {
        if on { gl.enable(f) } else { gl.disable(f) }
    }
}
