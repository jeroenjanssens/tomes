//! Display math as images with MathJax (TeX → SVG), run in QuickJS, and
//! drawn with resvg. Behind the `mathjax` feature: the measurement of step
//! 17, next to Typst's.

use rquickjs::{Context, Function, Runtime};

/// MathJax's TeX input and SVG output with the lite adaptor (no DOM),
/// bundled with esbuild: `globalThis.tex2svg(tex, display)`
const BUNDLE: &str = include_str!("../assets/mathjax/tex-svg.js");

/// The stack of a thread that runs MathJax
pub const STACK: usize = 16 * 1024 * 1024;

pub struct MathJax {
    _rt: Runtime,
    ctx: Context,
}

impl MathJax {
    pub fn new() -> Result<Self, String> {
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        // Below the stack of the thread it runs on (`STACK`)
        rt.set_max_stack_size(STACK - 4 * 1024 * 1024);
        let ctx = Context::full(&rt).map_err(|e| e.to_string())?;
        ctx.with(|ctx| ctx.eval::<(), _>(BUNDLE).map_err(|e| format!("loading MathJax: {e}")))?;
        Ok(MathJax { _rt: rt, ctx })
    }

    /// TeX to an SVG of the formula in a color
    pub fn svg(&self, tex: &str, color: &str) -> Result<String, String> {
        self.ctx.with(|ctx| {
            let f: Function = ctx.globals().get("tex2svg").map_err(|e| e.to_string())?;
            let svg: String = f.call((tex, true)).map_err(|e| format!("{e}"))?;
            // An error, or a command it doesn't know (drawn in red)
            if svg.contains("data-mjx-error") || svg.contains("merror") || svg.contains("fill=\"red\"") {
                return Err(format!("MathJax can't read {tex:?}"));
            }
            Ok(svg.replace("currentColor", color))
        })
    }

    /// TeX to pixels (RGBA, transparent), `px_per_ex` pixels per ex
    pub fn render(&self, tex: &str, color: &str, px_per_ex: f32) -> Result<image::RgbaImage, String> {
        let svg = self.svg(tex, color)?;
        // MathJax sizes its SVG in ex: make them pixels
        let re = regex::Regex::new(r#"(width|height)="([0-9.]+)ex""#).expect("a regex");
        let svg = re
            .replace_all(&svg, |c: &regex::Captures| {
                let v: f32 = c[2].parse().unwrap_or(1.0);
                format!("{}=\"{}\"", &c[1], v * px_per_ex)
            })
            .to_string();
        let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &Default::default()).map_err(|e| e.to_string())?;
        let (w, h) = (tree.size().width().ceil() as u32, tree.size().height().ceil() as u32);
        let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or("empty")?;
        resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pixmap.as_mut());
        image::RgbaImage::from_raw(w, h, pixmap.take()).ok_or_else(|| "pixels".into())
    }
}
