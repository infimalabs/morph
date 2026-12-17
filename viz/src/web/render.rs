use super::*;

pub(super) struct Pipeline {
    pub(super) transform: WebGlUniformLocation,
    pub(super) size: WebGlUniformLocation,
    pub(super) disc: WebGlUniformLocation,
    pub(super) glow: WebGlUniformLocation,
    /// Whether the dots drawn carry their own widths.
    pub(super) wide: WebGlUniformLocation,
    /// Two over the target's width and height while dots draw as quads.
    pub(super) quad: WebGlUniformLocation,
    /// The program that draws the scene.
    pub(super) program: WebGlProgram,
    /// The stacked dots' counting passes, where the context has them.
    stack: Option<Stack>,
    pub(super) knife: WebGlUniformLocation,
}

impl Pipeline {
    pub(super) fn new(gl: &Gl) -> Result<Self, JsValue> {
        let stack = Stack::new(gl)?;
        let program = link(gl, VERTEX, FRAGMENT)?;
        gl.use_program(Some(&program));
        gl.enable(Gl::DEPTH_TEST);
        let uniform = |name: &str| {
            gl.get_uniform_location(&program, name)
                .ok_or_else(|| format!("no uniform {name}"))
        };
        let (transform, size, disc) = (uniform("transform")?, uniform("size")?, uniform("disc")?);
        let (glow, wide) = (uniform("glow")?, uniform("wide")?);
        let quad = uniform("quad")?;
        let knife = uniform("knife")?;
        Ok(Self {
            transform,
            size,
            disc,
            glow,
            wide,
            quad,
            program,
            stack,
            knife,
        })
    }

    pub(super) fn counted(&self) -> bool {
        self.stack.is_some()
    }
}

// Plane: xyz is the normal, w the offset. Cylinder: xy is the centre,
// |z| = 2, 3, 4 for across, up, depth; positive hollows, negative keeps.
macro_rules! knife_glsl {
    () => {
        "uniform highp vec4 knife;
bool cylinder() { return abs(knife.z) >= 2.0; }
highp vec2 section(highp vec3 p) {
    return abs(knife.z) == 4.0 ? p.xy : (abs(knife.z) == 3.0 ? p.xz : p.yz);
}
bool outsideCut(highp vec2 offset) {
    return knife.z * (dot(offset, offset) - knife.w * knife.w) < 0.0;
}
bool removed(highp vec3 p) {
    if (!cylinder()) return dot(p, knife.xyz) > knife.w;
    return outsideCut(section(p) - knife.xy);
}
"
    };
}

// The knife clips interpolated scene coordinates, not screen coordinates.
// A driver caps point size, so larger dots use quads: `quad` holds two
// over the target width and height for these, and zeros otherwise.
const VERTEX: &str = concat!(
    "#version 300 es\n",
    knife_glsl!(),
    "
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 color;
layout(location = 2) in float width;
uniform mat4 transform;
uniform float size;
uniform bool wide;
uniform vec2 quad;
out vec3 tint;
out vec3 place;
out vec2 spot;
void main() {
    // A dot has one anchor, even when drawn as a quad. Reject it before
    // rasterization. Lines (size zero) need fragment cuts.
    if (size > 0.0 && removed(position)) {
        gl_Position = vec4(0.0, 0.0, 2.0, 1.0);
        gl_PointSize = 1.0;
        return;
    }
    gl_Position = transform * vec4(position, 1.0);
    float side = wide ? size * width : size;
    gl_PointSize = side;
    spot = quad.x > 0.0 ? vec2(gl_VertexID & 1, gl_VertexID >> 1) : vec2(-1.0);
    gl_Position.xy += (spot - 0.5) * side * quad * gl_Position.w;
    tint = color;
    place = position;
}"
);

const FRAGMENT: &str = concat!(
    "#version 300 es\nprecision mediump float;\n",
    knife_glsl!(),
    "
in vec3 tint;
in highp vec3 place;
in highp vec2 spot;
uniform bool disc;
uniform highp float size;
uniform float glow;
out vec4 pixel;
void main() {
    if (size == 0.0 && removed(place)) discard;
    if (disc) {
        vec2 d = (spot.x < 0.0 ? gl_PointCoord : spot) - 0.5;
        if (dot(d, d) > 0.25) discard;
    }
    pixel = vec4(tint * glow, 1.0);
}"
);

// One triangle over the whole target, from the vertex index alone.
const COVER: &str = "#version 300 es
void main() {
    vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

// A covered pixel's 1 and the log of how many dots cover it, scaled to sit
// well inside a half float; an empty pixel's zeros. Averaged over the frame,
// their ratio is the mean log count of the covered pixels.
const MEASURE: &str = "#version 300 es
precision highp float;
uniform highp sampler2D counts;
out vec4 stat;
void main() {
    float n = texelFetch(counts, ivec2(gl_FragCoord.xy), 0).a;
    stat = n < 0.5 ? vec4(0.0) : vec4(4096.0, 4096.0 * log(n), 0.0, 0.0);
}";

// A covered pixel's color is the mean tint of its dots, and its opacity
// rises with their count n against the frame's typical count g, the
// geometric mean over covered pixels: x / (1 + x) at x = 2n/g, the
// photographic curve, which puts a typical pixel at two thirds and nears 1
// without reaching it; a tenth is added below so one dot among many is
// still seen.
const EXPOSE: &str = "#version 300 es
precision highp float;
uniform highp sampler2D counts;
uniform highp sampler2D stats;
out vec4 pixel;
void main() {
    vec4 sum = texelFetch(counts, ivec2(gl_FragCoord.xy), 0);
    if (sum.a < 0.5) discard;
    vec2 mean = textureLod(stats, vec2(0.5), 99.0).rg;
    float typical = mean.r > 0.0 ? exp(mean.g / mean.r) : 1.0;
    float x = 2.0 * sum.a / typical;
    pixel = vec4(sum.rgb / sum.a, 0.1 + 0.9 * x / (1.0 + x));
}";

/// Brightness of one dot when dots stack additively straight onto the
/// canvas, where the context has no float target to count them in.
const STACKED: f32 = 0.3;

pub(super) struct Mesh {
    vao: WebGlVertexArrayObject,
    buffer: WebGlBuffer,
    /// Width factors for views that distinguish points by their role.
    widths: WebGlBuffer,
    /// Whether a scene gave `widths` anything to hold. Without widths every
    /// dot has width one.
    wide: bool,
    /// The largest width factor a scene gave, one without them.
    widest: f32,
    pub(super) vertices: i32,
    /// Floats the vertex buffer holds room for.
    capacity: usize,
    /// Elements `widths` holds room for.
    width_capacity: usize,
}

impl Mesh {
    pub(super) fn new(gl: &Gl) -> Result<Self, JsValue> {
        let vao = gl
            .create_vertex_array()
            .ok_or("WebGL2 has no vertex array")?;
        let buffer = gl.create_buffer().ok_or("WebGL2 has no buffer")?;
        let widths = gl.create_buffer().ok_or("WebGL2 has no buffer")?;
        gl.bind_vertex_array(Some(&vao));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        let float = size_of::<f32>() as i32;
        let stride = STRIDE as i32 * float;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 3, Gl::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_with_i32(1, 3, Gl::FLOAT, false, stride, 3 * float);
        gl.bind_vertex_array(None);
        Ok(Self {
            vao,
            buffer,
            widths,
            wide: false,
            widest: 1.0,
            vertices: 0,
            capacity: 0,
            width_capacity: 0,
        })
    }

    /// Give each vertex its own width factor, or none when `widths` is
    /// empty: the shader then reads no width at all, as a constant left on
    /// an unbound attribute is not kept by every phone's driver.
    pub(super) fn widen(&mut self, gl: &Gl, widths: &[f32]) {
        self.wide = !widths.is_empty();
        self.widest = widths.iter().copied().reduce(f32::max).unwrap_or(1.0);
        gl.bind_vertex_array(Some(&self.vao));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.widths));
        // SAFETY: as in `upload`.
        let view = unsafe { Float32Array::view(widths) };
        let float = size_of::<f32>();
        Self::refill(gl, &view, widths.len(), float, &mut self.width_capacity);
        if widths.is_empty() {
            gl.disable_vertex_attrib_array(2);
        } else {
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_with_i32(2, 1, Gl::FLOAT, false, 0, 0);
        }
        gl.bind_vertex_array(None);
    }

    /// Replace the contents of the bound array buffer with the `len`
    /// elements of `size` bytes that `view` shows. The store is kept while
    /// they fit, and a shorter draw ignores its tail. A store that must grow
    /// takes an eighth more than it is handed, so an arriving stream need
    /// not replace it every frame. An empty upload leaves the store alone:
    /// [`Mesh::rest`] gives it back.
    fn refill(gl: &Gl, view: &Object, len: usize, size: usize, capacity: &mut usize) {
        if len == 0 {
            return;
        }
        if len > *capacity {
            let spare = len + len / 8;
            let bytes = spare.checked_mul(size).map(i32::try_from);
            let Some(Ok(bytes)) = bytes else {
                // More bytes than a size can name: take the view alone.
                gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, view, Gl::DYNAMIC_DRAW);
                *capacity = len;
                return;
            };
            gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, bytes, Gl::DYNAMIC_DRAW);
            *capacity = spare;
        }
        gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, 0, view);
    }

    pub(super) fn upload(&mut self, gl: &Gl, data: &[f32]) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        // SAFETY: the view aliases wasm memory; nothing allocates before
        // WebGL copies it.
        let view = unsafe { Float32Array::view(data) };
        let float = size_of::<f32>();
        Self::refill(gl, &view, data.len(), float, &mut self.capacity);
        self.vertices = (data.len() / STRIDE) as i32;
    }

    /// Give back each store the last upload left nothing to draw from.
    pub(super) fn rest(&mut self, gl: &Gl) {
        let stores = [
            (&self.buffer, self.vertices > 0, &mut self.capacity),
            (&self.widths, self.wide, &mut self.width_capacity),
        ];
        for (buffer, drawn, capacity) in stores {
            if !drawn && *capacity > 0 {
                gl.bind_buffer(Gl::ARRAY_BUFFER, Some(buffer));
                gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, 0, Gl::DYNAMIC_DRAW);
                *capacity = 0;
            }
        }
    }

    /// Draw each vertex as a dot: a point, or where `square` a quad over the
    /// square a point of that size covers.
    fn dots(&self, gl: &Gl, square: bool) {
        gl.bind_vertex_array(Some(&self.vao));
        if square {
            (0..3).for_each(|index| gl.vertex_attrib_divisor(index, 1));
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, self.vertices);
            (0..3).for_each(|index| gl.vertex_attrib_divisor(index, 0));
        } else {
            gl.draw_arrays(Gl::POINTS, 0, self.vertices);
        }
    }

    /// Write `data` from vertex `from` on, keeping the vertices before it.
    /// The buffer grows by doubling, so dots arriving a few per frame cost
    /// what they add, not what came before.
    pub(super) fn append(&mut self, gl: &Gl, data: &[f32], from: usize) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        let float = size_of::<f32>();
        let mut start = from * STRIDE;
        if data.len() > self.capacity {
            self.capacity = (2 * data.len()).max(STRIDE << 12);
            let bytes = (self.capacity * float) as i32;
            gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, bytes, Gl::DYNAMIC_DRAW);
            start = 0;
        }
        if start < data.len() {
            // SAFETY: as in `upload`.
            let view = unsafe { Float32Array::view(&data[start..]) };
            let offset = (start * float) as i32;
            gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, offset, &view);
        }
        self.vertices = (data.len() / STRIDE) as i32;
    }
}

/// A float texture and the framebuffer that draws into it.
struct Target {
    frame: WebGlFramebuffer,
    texture: WebGlTexture,
}

impl Target {
    /// A target on texture unit `unit`, read with `filter`.
    pub(super) fn new(gl: &Gl, unit: u32, filter: u32) -> Result<Self, JsValue> {
        let texture = gl.create_texture().ok_or("WebGL2 has no texture")?;
        gl.active_texture(Gl::TEXTURE0 + unit);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, filter as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::NEAREST as i32);
        let frame = gl.create_framebuffer().ok_or("WebGL2 has no framebuffer")?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(&texture),
            0,
        );
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        Ok(Self { frame, texture })
    }
}

/// Stacked dots drawn by count. Every dot adds its tint and a count of one
/// to each pixel it covers in `counts`; `stats` takes each covered pixel's
/// log count, and its smallest mip is their mean over the frame; the canvas
/// then gets each pixel's mean tint at an opacity set by its count against
/// that typical one. So the brightness follows what is on screen: no dot
/// count, dot size or zoom clips it or leaves it dim.
struct Stack {
    counts: Target,
    stats: Target,
    measure: WebGlProgram,
    expose: WebGlProgram,
    /// The float format and type `counts` holds.
    format: (u32, u32),
    /// The size both targets were last given.
    size: (u32, u32),
}

impl Stack {
    /// The stack's targets and programs; `None` where the context can draw
    /// into no float texture. Counts are exact past sixteen million a pixel
    /// in 32-bit floats where those can blend, else to two thousand in
    /// halves.
    pub(super) fn new(gl: &Gl) -> Result<Option<Self>, JsValue> {
        // Asking for an extension is what enables it.
        let has = |name: &str| matches!(gl.get_extension(name), Ok(Some(_)));
        let float = has("EXT_color_buffer_float");
        let format = if float && has("EXT_float_blend") {
            (Gl::RGBA32F, Gl::FLOAT)
        } else if float || has("EXT_color_buffer_half_float") {
            (Gl::RGBA16F, Gl::HALF_FLOAT)
        } else {
            return Ok(None);
        };
        let counts = Target::new(gl, 0, Gl::NEAREST)?;
        let stats = Target::new(gl, 1, Gl::NEAREST_MIPMAP_NEAREST)?;
        let measure = link(gl, COVER, MEASURE)?;
        let expose = link(gl, COVER, EXPOSE)?;
        for (program, name, unit) in [
            (&measure, "counts", 0),
            (&expose, "counts", 0),
            (&expose, "stats", 1),
        ] {
            gl.use_program(Some(program));
            gl.uniform1i(gl.get_uniform_location(program, name).as_ref(), unit);
        }
        Ok(Some(Self {
            counts,
            stats,
            measure,
            expose,
            format,
            size: (0, 0),
        }))
    }

    /// Size both targets to the canvas and start an empty count: dots drawn
    /// next, each with alpha 1, add into `counts`. `false`, with nothing
    /// begun, where the context will not draw into targets of this size:
    /// a format it lists is still refused where memory is short.
    fn begin(&mut self, gl: &Gl, width: u32, height: u32) -> bool {
        if self.size != (width, height) {
            let (format, kind) = self.format;
            for (target, unit, format, kind) in [
                (&self.counts, 0, format, kind),
                (&self.stats, 1, Gl::RGBA16F, Gl::HALF_FLOAT),
            ] {
                gl.active_texture(Gl::TEXTURE0 + unit);
                gl.bind_texture(Gl::TEXTURE_2D, Some(&target.texture));
                let sized = gl
                    .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
                        Gl::TEXTURE_2D,
                        0,
                        format as i32,
                        width as i32,
                        height as i32,
                        0,
                        Gl::RGBA,
                        kind,
                        None,
                    );
                gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&target.frame));
                let complete =
                    gl.check_framebuffer_status(Gl::FRAMEBUFFER) == Gl::FRAMEBUFFER_COMPLETE;
                if sized.is_err() || !complete {
                    gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
                    return false;
                }
            }
            self.size = (width, height);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.counts.frame));
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.disable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE);
        true
    }

    /// Measure the count just drawn and lay it over `onto`, the canvas
    /// where that is none; the alpha there stays as it was.
    fn finish(&self, gl: &Gl, onto: Option<&WebGlFramebuffer>) {
        gl.bind_vertex_array(None);
        gl.disable(Gl::BLEND);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.stats.frame));
        gl.use_program(Some(&self.measure));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, onto);
        gl.active_texture(Gl::TEXTURE1);
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.enable(Gl::BLEND);
        gl.blend_func_separate(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA, Gl::ZERO, Gl::ONE);
        gl.use_program(Some(&self.expose));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.disable(Gl::BLEND);
        gl.enable(Gl::DEPTH_TEST);
    }
}

impl App {
    /// Draw a known picture through each path the dots can take and read it
    /// back: one dot beside three on one spot, plain and then counted. A
    /// counting path that does not give the two opacities its curve owes,
    /// 0.582 for one dot and 0.798 for three when the typical count is the
    /// square root of three, is dropped for adding on the canvas. The
    /// answer names the path kept, what was read where one failed, and the
    /// graphics chip.
    pub(super) fn prove(&mut self) -> Result<String, JsValue> {
        const SIDE: i32 = 16;
        const PLAIN: [u8; 3] = [255, 255, 0];
        const COUNTED: [u8; 3] = [148, 204, 0];
        let gl = &self.gl;
        let mut dots = Mesh::new(gl)?;
        let dot = |x: f32| [x, 0.0, 0.0, 1.0, 1.0, 1.0];
        dots.upload(gl, &[dot(-0.5), dot(0.5), dot(0.5), dot(0.5)].concat());
        let page = Target::new(gl, 2, Gl::NEAREST)?;
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA8 as i32,
            SIDE,
            SIDE,
            0,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            None,
        )?;
        #[rustfmt::skip]
        let identity = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        gl.uniform_matrix4fv_with_f32_array(Some(&self.pipeline.transform), false, &identity);
        gl.uniform1f(Some(&self.pipeline.size), 4.0);
        gl.uniform1i(Some(&self.pipeline.disc), 0);
        gl.uniform1i(Some(&self.pipeline.wide), 0);
        gl.uniform1f(Some(&self.pipeline.glow), 1.0);
        gl.uniform4f(Some(&self.pipeline.knife), 0.0, 0.0, 0.0, 1.0);
        gl.viewport(0, 0, SIDE, SIDE);
        // The red of the lone dot's middle, of the three's and of a corner.
        let read = || -> Result<[u8; 3], JsValue> {
            let (mut reds, mut pixel) = ([0; 3], [0; 4]);
            for (red, (x, y)) in reds.iter_mut().zip([(4, 8), (12, 8), (0, 0)]) {
                gl.read_pixels_with_opt_u8_array(
                    x,
                    y,
                    1,
                    1,
                    Gl::RGBA,
                    Gl::UNSIGNED_BYTE,
                    Some(&mut pixel),
                )?;
                *red = pixel[0];
            }
            Ok(reds)
        };
        let clear = || {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&page.frame));
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(Gl::COLOR_BUFFER_BIT);
        };
        gl.disable(Gl::DEPTH_TEST);
        clear();
        gl.bind_vertex_array(Some(&dots.vao));
        gl.draw_arrays(Gl::POINTS, 0, dots.vertices);
        let plain = read()?;
        clear();
        let mut counted = None;
        if let Some(stack) = self.pipeline.stack.as_mut()
            && stack.begin(gl, SIDE as u32, SIDE as u32)
        {
            gl.draw_arrays(Gl::POINTS, 0, dots.vertices);
            stack.finish(gl, Some(&page.frame));
            gl.use_program(Some(&self.pipeline.program));
            counted = Some(read()?);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.bind_vertex_array(None);
        gl.enable(Gl::DEPTH_TEST);
        gl.delete_framebuffer(Some(&page.frame));
        gl.delete_texture(Some(&page.texture));
        gl.delete_vertex_array(Some(&dots.vao));
        gl.delete_buffer(Some(&dots.buffer));
        gl.delete_buffer(Some(&dots.widths));

        let near = |read: [u8; 3], owed: [u8; 3]| {
            read.iter()
                .zip(owed)
                .all(|(&red, owed)| red.abs_diff(owed) <= 8)
        };
        let mut report = match counted {
            Some(read) if near(read, COUNTED) => "dots counted".to_string(),
            Some(read) => format!("dots added: counting read {read:?} for {COUNTED:?}"),
            None => "dots added: no float target".to_string(),
        };
        if !counted.is_some_and(|read| near(read, COUNTED)) {
            self.pipeline.stack = None;
        }
        if !near(plain, PLAIN) {
            write!(report, ", a plain dot read {plain:?} for {PLAIN:?}").ok();
        }
        // Firefox names the chip here; the others only under the extension.
        let named = |name: u32| {
            gl.get_parameter(name)
                .ok()
                .and_then(|name| name.as_string())
        };
        let chip = named(Gl::RENDERER)
            .filter(|name| name != "WebKit WebGL")
            .or_else(|| {
                gl.get_extension("WEBGL_debug_renderer_info").ok()??;
                named(0x9246)
            })
            .unwrap_or_default();
        write!(report, " · {chip}").ok();
        Ok(report)
    }

    /// Keep the stores through a walk, release unused ones at rest.
    pub(super) fn rest(&mut self) {
        for mesh in [&mut self.points, &mut self.lines] {
            mesh.rest(&self.gl);
        }
    }

    /// Give each of the scene's labels a span, reusing those already made,
    /// and measure the spans again when a text changed.
    pub(super) fn label(&mut self) {
        let mut changed = false;
        for (index, label) in self.scene.labels.iter().enumerate() {
            if index == self.tags.len() {
                let Some(tag) = self
                    .document
                    .create_element("span")
                    .ok()
                    .and_then(|tag| tag.dyn_into::<HtmlElement>().ok())
                else {
                    break;
                };
                if self.overlay.append_child(&tag).is_err() {
                    break;
                }
                self.tags.push(tag);
                self.tagged.push(String::new());
            }
            if self.tagged[index] != label.text {
                self.tags[index].set_text_content(Some(&label.text));
                self.tagged[index].clone_from(&label.text);
                changed = true;
            }
        }
        if !changed && self.extents.len() == self.tags.len() {
            return;
        }
        // One layout for all the spans; a frame then places them by these.
        self.extents.clear();
        self.extents.extend(
            self.tags
                .iter()
                .map(|tag| [tag.offset_width() as f32, tag.offset_height() as f32]),
        );
    }

    pub(super) fn knife(&self) -> Option<Knife> {
        if self.detector.face.is_some() {
            return None;
        }
        let read = self.read();
        Knife::new(
            &read.knife,
            read.cut as f32,
            read.axis,
            read.centre,
            &self.scene,
        )
    }

    /// No knife is the always-true half-space 0 ≤ 1.
    fn cut(&self, location: &WebGlUniformLocation) {
        let knife = self.knife().map_or([0., 0., 0., 1.], Knife::uniform);
        self.gl.uniform4fv_with_f32_array(Some(location), &knife);
    }

    /// Draw, pick and label through the same display frame. Knife tests
    /// still use the unrotated chart coordinates in the vertex buffer.
    pub(super) fn projection(&self) -> [f32; 16] {
        let mut matrix = self.orbit.matrix(self.aspect());
        let read = self.read();
        if let Some(turn) = read.steady {
            crate::scene::axis::align(&mut matrix, turn);
        }
        matrix
    }

    pub(super) fn draw(&mut self) {
        // The draw after a rebuild starts from an idle GPU and waits for it
        // to finish, so its time counts this frame's work alone.
        let started = self.measured.map(|_| {
            self.gl.finish();
            now()
        });
        let seated = (!self.moved).then_some(self.pose);
        if seated != self.seated {
            self.seated = seated;
            let name = seated.map_or("", Pose::name);
            let _ = self.body.set_attribute("data-pose", name);
        }
        self.gizmo.draw(&self.orbit);
        let ratio = self.window.device_pixel_ratio();
        let asked = [self.canvas.client_width(), self.canvas.client_height()]
            .map(|side| (f64::from(side) * ratio).round() as u32);
        if [self.canvas.width(), self.canvas.height()] != asked {
            self.canvas.set_width(asked[0]);
            self.canvas.set_height(asked[1]);
        }
        let gl = &self.gl;
        // The context may give a smaller buffer than the canvas asks for.
        let width = gl.drawing_buffer_width().max(1) as u32;
        let height = gl.drawing_buffer_height().max(1) as u32;
        gl.viewport(0, 0, width as i32, height as i32);
        gl.clear_color(0.05, 0.07, 0.09, 1.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        let matrix = self.projection();
        gl.uniform_matrix4fv_with_f32_array(Some(&self.pipeline.transform), false, &matrix);

        // Lines draw opaque; the knife cuts them as it does the dots.
        gl.uniform1f(Some(&self.pipeline.glow), 1.0);
        gl.uniform1f(Some(&self.pipeline.size), 0.0);
        gl.uniform1i(Some(&self.pipeline.wide), 0);
        gl.uniform2f(Some(&self.pipeline.quad), 0.0, 0.0);
        self.cut(&self.pipeline.knife);
        gl.uniform1i(Some(&self.pipeline.disc), 0);
        gl.bind_vertex_array(Some(&self.lines.vao));
        for strip in &self.scene.strips {
            gl.draw_arrays(Gl::LINE_STRIP, strip.start as i32, strip.len() as i32);
        }

        if self.points.vertices > 0 {
            // Size each point to the spacing its share of the box's front
            // face allows at the target's depth.
            let [x0, y0, _, x1, y1, _] = self.scene.bounds;
            let pixels = 1.0 / self.orbit.units_per_pixel(height as f32);
            let area = (x1 - x0) * (y1 - y0) * pixels * pixels;
            let spacing = (area / self.points.vertices as f32).sqrt();
            let size = (0.85 * spacing).clamp(1.0, 12.0 * ratio as f32);
            self.neighbors.radius = size / (2. * ratio as f32);
            gl.uniform1f(Some(&self.pipeline.size), size);
            gl.uniform1i(Some(&self.pipeline.disc), i32::from(size >= 3.0));
            let square = size * self.points.widest > self.cap;
            if square {
                gl.uniform2f(
                    Some(&self.pipeline.quad),
                    2.0 / width as f32,
                    2.0 / height as f32,
                );
            }
            gl.uniform1i(Some(&self.pipeline.wide), i32::from(self.points.wide));
            // Stacked, no dot hides another: a pixel's brightness counts the
            // dots along its line of sight.
            let stacked = self.read().stack && self.detector.face.is_none();
            let counted = stacked
                && self
                    .pipeline
                    .stack
                    .as_mut()
                    .is_some_and(|stack| stack.begin(gl, width, height));
            if stacked && !counted {
                // A context that refused the targets is not asked again.
                self.pipeline.stack = None;
                gl.disable(Gl::DEPTH_TEST);
                gl.enable(Gl::BLEND);
                gl.blend_func(Gl::ONE, Gl::ONE);
                gl.uniform1f(Some(&self.pipeline.glow), STACKED);
            }
            self.points.dots(gl, square);
            if let (true, Some(stack)) = (counted, &self.pipeline.stack) {
                stack.finish(gl, None);
                gl.use_program(Some(&self.pipeline.program));
            } else if stacked {
                gl.disable(Gl::BLEND);
                gl.enable(Gl::DEPTH_TEST);
            }
        }
        gl.bind_vertex_array(None);
        self.place(&matrix);
        if let (Some((vertices, [library, layout, upload])), Some(started)) =
            (self.measured.take(), started)
        {
            self.gl.finish();
            let text = format!(
                "{vertices} v · library {library:.1} · layout {layout:.1} · upload {upload:.1} \
                 · draw {:.1} ms · {}",
                now() - started,
                self.report,
            );
            self.output.timing.show(&text);
        }
    }

    /// Move each label's span over its projected anchor; hide those off the
    /// canvas, behind the eye, or left over from a larger scene, and those
    /// whose text would print over a label listed before them, which
    /// [`clear`] decides.
    fn place(&mut self, matrix: &[f32; 16]) {
        let (w, h) = (
            self.canvas.client_width() as f32,
            self.canvas.client_height() as f32,
        );
        let knife = self.knife();
        self.kept.clear();
        self.kept
            .extend(self.decision.place(&self.scene, matrix, [w, h], knife));
        self.neighbors.draw(
            &self.scene.points,
            self.clock.is_some(),
            crate::scene::neighbors::Screen {
                matrix,
                size: [w, h],
                knife,
            },
            &mut self.kept,
        );
        if self.read().gaps {
            self.gaps.place(matrix, w, h);
        }
        if self.read().tree {
            self.tree.place(matrix, w, h);
        }
        if self.detector.face.is_some() {
            self.detector.place(matrix, [w, h]);
        }
        if self.reading {
            self.forecast.place(&self.scene, matrix, [w, h], knife);
        }
        if let Some(study) = &self.read().register {
            self.controls.register.place(study, matrix, [w, h]);
        }
        if self.read().shadows.is_some() {
            self.controls.shadows.place(matrix, [w, h]);
        }
        for (index, tag) in self.tags.iter().enumerate() {
            let style = tag.style();
            let at = self.scene.labels.get(index).and_then(|label| {
                if knife.is_some_and(|k| k.removes(label.at)) {
                    return None;
                }
                let [x, y] = project(matrix, label.at)?;
                if x.abs() > 1.0 || y.abs() > 1.0 {
                    return None;
                }
                let (x, y) = ((x + 1.0) / 2.0 * w, (1.0 - y) / 2.0 * h);
                let [width, height] = self.extents[index];
                let [left, right] = label.side.edges(x, width);
                let text = [left, y - height / 2.0, right, y + height / 2.0];
                clear(&self.kept, text).then(|| {
                    self.kept.push(text);
                    ([x, y], label.side)
                })
            });
            let _ = match at {
                Some(([x, y], side)) => style.set_property(
                    "transform",
                    &format!(
                        "translate({x:.1}px, {y:.1}px) translate({}, -50%)",
                        match side {
                            Side::Center => "-50%",
                            Side::Left => "-100%",
                            Side::Right => "0%",
                        },
                    ),
                ),
                None => style.set_property("transform", "translate(-9999px, 0)"),
            };
        }
    }
}

fn link(gl: &Gl, vertex: &str, fragment: &str) -> Result<WebGlProgram, JsValue> {
    let program = gl.create_program().ok_or("WebGL2 has no program")?;
    gl.attach_shader(&program, &compile(gl, Gl::VERTEX_SHADER, vertex)?);
    gl.attach_shader(&program, &compile(gl, Gl::FRAGMENT_SHADER, fragment)?);
    gl.link_program(&program);
    if gl
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .as_bool()
        == Some(true)
    {
        Ok(program)
    } else {
        Err(gl.get_program_info_log(&program).unwrap_or_default().into())
    }
}

fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl.create_shader(kind).ok_or("WebGL2 has no shader")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .as_bool()
        == Some(true)
    {
        Ok(shader)
    } else {
        Err(gl.get_shader_info_log(&shader).unwrap_or_default().into())
    }
}
