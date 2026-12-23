use crate::{controls::Controls, painter::Painter};
use mltg::{Context, Direct2D, Result};
use winsafe::HWND;

pub(super) struct Surface {
    target: mltg::d2d::RenderTarget,
    painter: Painter,
    context: Context<Direct2D>,
    size: (u32, u32),
}

impl Surface {
    pub(super) fn new(window: &HWND, size: (u32, u32), scale: i32) -> Result<Self> {
        let context = Context::new(Direct2D::new()?)?;
        context.set_scale_factor(scale as f32 / 100.);
        let target = context.create_render_target(window.ptr(), size)?;
        let painter = Painter::new(context.create_factory(), crate::theme::Theme::NAVY)?;
        Ok(Self {
            target,
            painter,
            context,
            size,
        })
    }
    pub(super) fn label_hit(
        &self,
        e: &crate::editor::Editor,
        clip: [i32; 4],
    ) -> Result<Option<flow_domain::ElementId>> {
        self.painter.label_hit(e, clip)
    }
    pub(super) fn field_hit(
        &self,
        input: &crate::input::Input,
        at: (i32, i32, i32),
    ) -> Result<usize> {
        self.painter.field_hit(input, at)
    }
    pub(super) fn draw(&mut self, size: (u32, u32), state: &Controls) -> Result<()> {
        let theme = state.preview.unwrap_or(state.theme);
        if self.painter.theme() != theme {
            self.painter = Painter::new(self.context.create_factory(), theme)?;
        }
        if self.size != size {
            self.context.resize_target(&mut self.target, size)?;
            self.size = size;
        }
        self.context
            .draw(&self.target, |cmd| self.painter.draw(cmd, state))?
    }
}
