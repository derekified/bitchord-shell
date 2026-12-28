use glow::HasContext;
use std::path::Path;

pub fn compile_shader(gl: &glow::Context, ty: u32, src: &str) -> Result<glow::Shader, String> {
    unsafe {
        let sh = gl.create_shader(ty).map_err(|e| e.to_string())?;
        gl.shader_source(sh, src);
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            let log = gl.get_shader_info_log(sh);
            gl.delete_shader(sh);
            return Err(log);
        }
        Ok(sh)
    }
}

pub fn link_program(
    gl: &glow::Context,
    vs: glow::Shader,
    fs: glow::Shader,
) -> Result<glow::Program, String> {
    unsafe {
        let prog = gl.create_program().map_err(|e| e.to_string())?;
        gl.attach_shader(prog, vs);
        gl.attach_shader(prog, fs);
        gl.link_program(prog);
        if !gl.get_program_link_status(prog) {
            let log = gl.get_program_info_log(prog);
            gl.delete_program(prog);
            return Err(log);
        }
        Ok(prog)
    }
}

pub fn load_shader_pair(
    gl: &glow::Context,
    vert_path: &Path,
    frag_path: &Path,
) -> Result<glow::Program, String> {
    let vert_src = std::fs::read_to_string(vert_path)
        .map_err(|e| format!("{}: {e}", vert_path.display()))?;
    let frag_src = std::fs::read_to_string(frag_path)
        .map_err(|e| format!("{}: {e}", frag_path.display()))?;
    let vs = compile_shader(gl, glow::VERTEX_SHADER, &vert_src)?;
    let fs = compile_shader(gl, glow::FRAGMENT_SHADER, &frag_src)?;
    link_program(gl, vs, fs)
}

pub fn uniform_location(
    gl: &glow::Context,
    prog: glow::Program,
    name: &str,
) -> Option<glow::UniformLocation> {
    unsafe { gl.get_uniform_location(prog, name) }
}
