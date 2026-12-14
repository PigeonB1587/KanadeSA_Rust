//! Native macroquad display-list renderer. Only mask fragments sample their backdrop.
use super::{
    design::*,
    frame::{Frame, Paint},
    icons, layout,
    textures::Cache,
};
use macroquad::{
    miniquad::{BlendFactor, BlendState, BlendValue, Equation},
    prelude::*,
};

pub(crate) struct Renderer {
    masks: [Texture2D; 4],
    blur: Material,
    clip: Material,
    pub(super) cache: Cache,
}
impl Renderer {
    pub(super) fn wardrobe(&self, lab: f32) {
        for (key, shift) in [
            ("assets/ui/studio/UndergroundBGLab.png", lab - 1.),
            ("assets/ui/studio/UndergroundBGCustomize.png", lab),
        ] {
            if shift.abs() >= 1. {
                continue;
            }
            if let Some(tex) = self.cache.get(key) {
                let screen = vec2(screen_width(), screen_height());
                let s = vec2(tex.width(), tex.height());
                let size = s * (screen.x / s.x).max(screen.y / s.y);
                let p = (screen - size) * 0.5;
                draw_texture_ex(
                    tex,
                    p.x + shift * size.x,
                    p.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
            }
        }
    }
    pub(crate) fn new() -> Result<Self, String> {
        let mask = |shape: Shape| -> Result<Texture2D, String> {
            let mut image =
                crate::assets::decode_png(format!("assets/ui/{}.png", shape.slice().0))?;
            icons::whiten(&mut image.bytes);
            Ok(Texture2D::from_image(&image))
        };
        let material = |fragment, uniforms| {
            load_material(
                ShaderSource::Glsl {
                    vertex: VERT,
                    fragment,
                },
                MaterialParams {
                    uniforms,
                    pipeline_params: PipelineParams {
                        color_blend: Some(BlendState::new(
                            Equation::Add,
                            BlendFactor::Value(BlendValue::SourceAlpha),
                            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                        )),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .map_err(|e| e.to_string())
        };
        let blur = material(FRAG, vec![UniformDesc::new("Step", UniformType::Float2)])?;
        let clip = material(
            CLIP,
            vec![
                UniformDesc::new("Bounds", UniformType::Float4),
                UniformDesc::new("Fade", UniformType::Float4),
                UniformDesc::new("Rounded", UniformType::Float3),
            ],
        )?;
        Ok(Self {
            masks: [
                mask(Shape::Panel)?,
                mask(Shape::Booth)?,
                mask(Shape::Button)?,
                mask(Shape::Outline)?,
            ],
            blur,
            clip,
            cache: Cache::new().map_err(|e| e.to_string())?,
        })
    }
    pub(crate) fn opening(&self, r: Rect, light: bool) {
        self.shape(r, Shape::Panel, Palette::new(light).panel);
    }
    fn shape(&self, r: Rect, s: Shape, c: Color) {
        if r.w <= 0. || r.h <= 0. {
            return;
        }
        let mask = if s == Shape::Card { Shape::Panel } else { s };
        let tex = &self.masks[mask as usize];
        let (_, border, corner) = s.slice();
        let k = corner.min(r.w * 0.5).min(r.h * 0.5);
        let x = [r.x, r.x + k, r.right() - k, r.right()];
        let y = [r.y, r.y + k, r.bottom() - k, r.bottom()];
        let u = [0., border, tex.width() - border, tex.width()];
        let v = [0., border, tex.height() - border, tex.height()];
        if matches!(s, Shape::Booth | Shape::Panel) {
            let size = layout::size();
            self.blur
                .set_uniform("Step", vec2(3. / size.x, 3. / size.y));
            gl_use_material(&self.blur);
        }
        for j in 0..3 {
            for i in 0..3 {
                let src = Rect::new(u[i], v[j], u[i + 1] - u[i], v[j + 1] - v[j]);
                draw_texture_ex(
                    tex,
                    x[i],
                    y[j],
                    c,
                    DrawTextureParams {
                        dest_size: Some(vec2(x[i + 1] - x[i], y[j + 1] - y[j])),
                        source: Some(src),
                        ..Default::default()
                    },
                );
            }
        }
        if matches!(s, Shape::Booth | Shape::Panel) {
            gl_use_default_material();
        }
    }
    pub(super) fn draw(&self, f: &Frame, fonts: [&Font; 4], focus: Option<Rect>) {
        layout::begin();
        let mut clipped = false;
        for &(r, ref p) in &f.paint {
            match p {
                Paint::Viewport(true) => {
                    let width = layout::regions(f.size).0.x;
                    let dpi = screen_dpi_scale();
                    set_camera(&Camera2D {
                        target: vec2(width, f.size.y) * 0.5,
                        zoom: vec2(2. / width, 2. / f.size.y),
                        viewport: Some((
                            0,
                            0,
                            (width / f.size.x * screen_width() * dpi).round() as i32,
                            (screen_height() * dpi).round() as i32,
                        )),
                        ..Default::default()
                    });
                }
                Paint::Viewport(false) => layout::begin(),
                Paint::Clip(horizontal, start, end) => {
                    clipped = true;
                    self.clip.set_uniform("Rounded", Vec3::ZERO);
                    self.clip
                        .set_uniform("Bounds", vec4(r.x, r.y, r.right(), r.bottom()));
                    self.clip.set_uniform(
                        "Fade",
                        if *horizontal {
                            vec4(*start, 0., *end, 0.)
                        } else {
                            vec4(0., *start, 0., *end)
                        },
                    );
                    gl_use_material(&self.clip);
                }
                Paint::EndClip => {
                    clipped = false;
                    gl_use_default_material()
                }
                Paint::Shape(s, c) => self.shape(r, *s, *c),
                Paint::Text(t, size, c, left) => {
                    let font = fonts[usize::from(!t.is_ascii()) * 2 + usize::from(*size >= BODY)];
                    text_at(font, r, t, *size, *c, *left);
                }
                Paint::Solid(c) => draw_rectangle(r.x, r.y, r.w, r.h, *c),
                Paint::Image(key, c, rotation, radius) => {
                    if let Some(tex) = self.cache.get(key) {
                        let scale = (r.w / tex.width()).min(r.h / tex.height());
                        let size = vec2(tex.width(), tex.height()) * scale;
                        let origin = r.center() - size * 0.5;
                        if *radius > 0. {
                            if !clipped {
                                self.clip
                                    .set_uniform("Bounds", vec4(r.x, r.y, r.right(), r.bottom()));
                                self.clip.set_uniform("Fade", Vec4::ZERO);
                                gl_use_material(&self.clip);
                            }
                            self.clip.set_uniform(
                                "Rounded",
                                size.extend(radius.min(size.min_element() * 0.5)),
                            );
                        }
                        draw_texture_ex(
                            tex,
                            origin.x,
                            origin.y,
                            *c,
                            DrawTextureParams {
                                dest_size: Some(size),
                                rotation: *rotation,
                                ..Default::default()
                            },
                        );
                        if *radius > 0. {
                            self.clip.set_uniform("Rounded", Vec3::ZERO);
                            if !clipped {
                                gl_use_default_material();
                            }
                        }
                    }
                }
            }
        }
        if let Some(r) = focus {
            let b = layout::inset(r, -STROKE);
            self.shape(b, Shape::Outline, WHITE);
        }
    }
}
pub(crate) fn label(font: &Font, r: Rect, text: &str, size: u16, c: Color) {
    text_at(font, r, text, size, c, false);
}
fn text_at(font: &Font, r: Rect, text: &str, size: u16, c: Color, left: bool) {
    let mut name: String = text.chars().take(100).collect();
    let mut clipped = name.len() < text.len();
    while !name.is_empty()
        && measure_text(&name, Some(font), size, 1.).width
            > r.w - GAP - if clipped { size as f32 } else { 0. }
    {
        name.pop();
        clipped = true;
    }
    if clipped {
        name.push('…');
    }
    if name.is_empty() {
        return;
    }
    let d = measure_text(&name, Some(font), size, 1.);
    draw_text_ex(
        &name,
        if left {
            r.x
        } else {
            r.center().x - d.width * 0.5
        },
        r.center().y - d.height * 0.5 + d.offset_y,
        TextParams {
            font: Some(font),
            font_size: size,
            color: c,
            ..Default::default()
        },
    );
}
const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model, Projection;
varying mediump vec2 uv, pos, logical;
varying lowp vec4 tint;
void main(){logical=position.xy;gl_Position=Projection*Model*vec4(position,1.);pos=gl_Position.xy*.5+.5;uv=texcoord;tint=color0/255.;}
"#;
const FRAG: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture, _ScreenTexture;
uniform vec2 Step;
varying mediump vec2 uv, logical;
varying lowp vec4 tint;
void main(){
 float a=texture2D(Texture,uv).a;
 vec2 pos=logical*Step/3.;
 pos.y=1.-pos.y;
 if(a==0.) discard;
 vec3 sum=vec3(0.);
 for(int y=-2;y<=2;y++)for(int x=-2;x<=2;x++)sum+=texture2D(_ScreenTexture,pos+Step*vec2(float(x),float(y))).rgb;
 gl_FragColor=vec4(mix(sum/25.,tint.rgb,tint.a),a*min(tint.a*1.5,1.));
}
"#;

const CLIP: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
uniform vec4 Bounds, Fade;
uniform vec3 Rounded;
varying mediump vec2 uv, logical;
varying lowp vec4 tint;
void main(){
 vec4 d=vec4(logical-Bounds.xy,Bounds.zw-logical);
 if(any(lessThan(d,vec4(0.)))) discard;
 vec4 m=smoothstep(vec4(0.),max(Fade,vec4(.01)),d);
 if(Rounded.z>0.) {
   vec2 q=Rounded.z-min(uv,1.-uv)*Rounded.xy;
   m.x*=1.-smoothstep(Rounded.z-.5,Rounded.z+.5,length(max(q,vec2(0.))));
 }
 gl_FragColor=texture2D(Texture,uv)*tint*vec4(1.,1.,1.,m.x*m.y*m.z*m.w);
}
"#;
