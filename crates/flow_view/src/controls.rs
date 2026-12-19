use super::{Intent, select::select};
use alloc::{rc::Rc, string::String};
use winsafe::{self as w, co, gui, prelude::*};

#[derive(Clone)]
pub(super) struct Controls {
    old: gui::Edit,
    new: gui::Edit,
    layout_filter: gui::CheckBox,
    confirmed: gui::CheckBox,
    report: gui::Edit,
    dispatch: Rc<dyn Fn(Intent) -> Option<String>>,
}

fn button(window: &gui::WindowMain, text: &str, x: i32, y: i32) -> gui::Button {
    gui::Button::new(
        window,
        gui::ButtonOpts {
            text,
            position: gui::dpi(x, y),
            width: gui::dpi_x(112),
            height: gui::dpi_y(32),
            ..Default::default()
        },
    )
}

fn path(window: &gui::WindowMain, y: i32) -> gui::Edit {
    gui::Edit::new(
        window,
        gui::EditOpts {
            position: gui::dpi(144, y),
            width: gui::dpi_x(672),
            height: gui::dpi_y(28),
            control_style: co::ES::READONLY | co::ES::AUTOHSCROLL,
            resize_behavior: (gui::Horz::Resize, gui::Vert::None),
            ..Default::default()
        },
    )
}

impl Controls {
    pub(super) fn new(
        window: &gui::WindowMain,
        dispatch: Rc<dyn Fn(Intent) -> Option<String>>,
    ) -> Self {
        Self {
            old: path(window, 22),
            new: path(window, 64),
            dispatch,
            confirmed: gui::CheckBox::new(
                window,
                gui::CheckBoxOpts {
                    text: "同じプロセスから作成した新旧の版です",
                    position: gui::dpi(24, 110),
                    size: gui::dpi(294, 32),
                    ..Default::default()
                },
            ),
            layout_filter: gui::CheckBox::new(
                window,
                gui::CheckBoxOpts {
                    text: "配置を隠す",
                    position: gui::dpi(324, 110),
                    size: gui::dpi(124, 32),
                    ..Default::default()
                },
            ),
            report: gui::Edit::new(
                window,
                gui::EditOpts {
                    text: "旧版と新版の BPMN ファイルを選んでください。入力ファイルは変更しません。",
                    position: gui::dpi(24, 160),
                    width: gui::dpi_x(792),
                    height: gui::dpi_y(416),
                    control_style: co::ES::MULTILINE | co::ES::READONLY | co::ES::AUTOVSCROLL,
                    window_style: co::WS::CHILD
                        | co::WS::VISIBLE
                        | co::WS::TABSTOP
                        | co::WS::VSCROLL,
                    resize_behavior: (gui::Horz::Resize, gui::Vert::Resize),
                    ..Default::default()
                },
            ),
        }
    }

    pub(super) fn bind(&self, window: &gui::WindowMain) {
        self.choose(
            window,
            button(window, "旧版を選択", 24, 20),
            self.old.clone(),
        );
        self.choose(
            window,
            button(window, "新版を選択", 24, 62),
            self.new.clone(),
        );
        let ui = self.clone();
        button(window, "新旧を入替", 456, 110)
            .on()
            .bn_clicked(move || {
                let old = ui.old.text()?;
                ui.old.set_text(&ui.new.text()?)?;
                ui.new.set_text(&old)?;
                ui.reset()
            });
        let ui = self.clone();
        button(window, "比較する", 580, 110)
            .on()
            .bn_clicked(move || ui.compare());
        let ui = self.clone();
        button(window, "中止", 704, 110).on().bn_clicked(move || {
            if let Some(message) = (ui.dispatch)(Intent::Cancel) {
                ui.report.set_text(&message)?;
            }
            Ok(())
        });
        let ui = self.clone();
        self.layout_filter
            .on()
            .bn_clicked(move || ui.update(Intent::Redisplay(ui.visibility())));
        let ui = self.clone();
        self.confirmed.on().bn_clicked(move || {
            if !ui.confirmed.is_checked() {
                ui.reset()?;
            }
            Ok(())
        });
    }

    fn choose(&self, window: &gui::WindowMain, picker: gui::Button, field: gui::Edit) {
        let ui = self.clone();
        let owner = window.clone();
        picker.on().bn_clicked(move || {
            if let Some(path) = select(&owner)? {
                field.set_text(&path)?;
                ui.reset()?;
            }
            Ok(())
        });
    }

    fn reset(&self) -> w::AnyResult<()> {
        (self.dispatch)(Intent::Clear);
        self.confirmed.set_check(false);
        self.report
            .set_text("新旧のファイルと由来を確認して「比較する」を押してください。")?;
        Ok(())
    }

    fn compare(&self) -> w::AnyResult<()> {
        let old = self.old.text()?;
        let new = self.new.text()?;
        if old.is_empty() || new.is_empty() {
            self.report.set_text("旧版と新版を両方選んでください。")?;
        } else if !self.confirmed.is_checked() {
            self.report
                .set_text("同じ由来の版であることを確認してください。")?;
        } else if let Some(message) = (self.dispatch)(Intent::Compare { old, new }) {
            self.report.set_text(&message)?;
        }
        Ok(())
    }

    pub(super) fn refresh(&self) -> w::AnyResult<()> {
        self.update(Intent::Poll(self.visibility()))
    }

    fn visibility(&self) -> crate::LayoutVisibility {
        if self.layout_filter.is_checked() {
            crate::LayoutVisibility::Hidden
        } else {
            crate::LayoutVisibility::Visible
        }
    }

    fn update(&self, intent: Intent) -> w::AnyResult<()> {
        if let Some(message) = (self.dispatch)(intent) {
            self.report.set_text(&message.replace('\n', "\r\n"))?;
        }
        Ok(())
    }
}
