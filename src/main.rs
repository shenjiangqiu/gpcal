use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, KeyDownEvent, SharedString, Stateful,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        gpui_kit::init(cx);

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(380.), px(620.)), cx);

        let _ = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("gpcal")),
                    ..Default::default()
                }),
                app_id: Some("gpcal".to_string()),
                focus: true,
                ..Default::default()
            },
            cx,
            |window, cx| {
                cx.new(|cx| {
                    let calculator = Calculator::new(cx);
                    calculator.focus_handle.focus(window, cx);
                    calculator
                })
            },
        )
        .expect("failed to open window");

        cx.activate(true);
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        }
    }
}

struct Calculator {
    /// The text currently shown on the display.
    display: String,
    /// The left-hand operand of a pending operation.
    stored: Option<f64>,
    /// The operation waiting for its right-hand operand.
    pending: Option<Op>,
    /// Whether the next digit starts a brand new number.
    fresh: bool,
    /// Whether the display shows an error (e.g. division by zero).
    error: bool,
    focus_handle: FocusHandle,
}

impl Calculator {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            display: "0".to_string(),
            stored: None,
            pending: None,
            fresh: true,
            error: false,
            focus_handle: cx.focus_handle(),
        }
    }

    fn press(&mut self, key: &str) {
        match key {
            "C" => self.clear(),
            "⌫" => self.backspace(),
            "%" => self.percent(),
            "±" => self.negate(),
            "." => self.dot(),
            "=" => self.equals(),
            "÷" => self.operator(Op::Div),
            "×" => self.operator(Op::Mul),
            "−" => self.operator(Op::Sub),
            "+" => self.operator(Op::Add),
            digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                self.digit(digit.as_bytes()[0] as char)
            }
            _ => {}
        }
    }

    fn digit(&mut self, digit: char) {
        if self.error {
            self.clear();
        }

        if self.fresh || self.display == "0" {
            self.display.clear();
            self.display.push(digit);
            self.fresh = false;
        } else if self.display.len() < 16 {
            self.display.push(digit);
        }
    }

    fn dot(&mut self) {
        if self.error {
            self.clear();
        }

        if self.fresh {
            self.display = "0.".to_string();
            self.fresh = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn operator(&mut self, op: Op) {
        if self.error {
            return;
        }

        let current = self.current();

        if let (Some(stored), Some(pending)) = (self.stored, self.pending) {
            // Fold the previous operation before starting a new one,
            // unless the user is just changing their mind about the operator.
            if !self.fresh {
                match self.apply(stored, current, pending) {
                    Some(result) => {
                        self.stored = Some(result);
                        self.display = format_number(result);
                    }
                    None => {
                        self.set_error();
                        return;
                    }
                }
            }
        } else {
            self.stored = Some(current);
        }

        self.pending = Some(op);
        self.fresh = true;
    }

    fn equals(&mut self) {
        if self.error {
            return;
        }

        let (Some(stored), Some(op)) = (self.stored, self.pending) else {
            return;
        };

        let current = self.current();
        match self.apply(stored, current, op) {
            Some(result) => {
                self.display = format_number(result);
                self.stored = Some(result);
            }
            None => {
                self.set_error();
                return;
            }
        }

        self.pending = None;
        self.fresh = true;
    }

    fn apply(&self, left: f64, right: f64, op: Op) -> Option<f64> {
        let result = match op {
            Op::Add => left + right,
            Op::Sub => left - right,
            Op::Mul => left * right,
            Op::Div => {
                if right == 0.0 {
                    return None;
                }
                left / right
            }
        };

        result.is_finite().then_some(result)
    }

    fn percent(&mut self) {
        if self.error {
            return;
        }

        let value = self.current() / 100.0;
        self.display = format_number(value);
        self.fresh = true;
    }

    fn negate(&mut self) {
        if self.error {
            self.clear();
            return;
        }

        if self.display == "0" {
            return;
        }

        if let Some(rest) = self.display.strip_prefix('-') {
            self.display = rest.to_string();
        } else {
            self.display.insert(0, '-');
        }
    }

    fn backspace(&mut self) {
        if self.error {
            self.clear();
            return;
        }

        if self.fresh {
            self.display = "0".to_string();
            return;
        }

        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_string();
        }
    }

    fn clear(&mut self) {
        self.display = "0".to_string();
        self.stored = None;
        self.pending = None;
        self.fresh = true;
        self.error = false;
    }

    fn set_error(&mut self) {
        self.display = "Error".to_string();
        self.stored = None;
        self.pending = None;
        self.fresh = true;
        self.error = true;
    }

    fn current(&self) -> f64 {
        self.display.parse::<f64>().unwrap_or(0.0)
    }

    fn history(&self) -> String {
        match (self.stored, self.pending) {
            (Some(value), Some(op)) => format!("{} {}", format_number(value), op.symbol()),
            _ => String::new(),
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        let typed = keystroke.key_char.as_deref().unwrap_or(key);

        let action = match key {
            "enter" => Some("="),
            "escape" => Some("C"),
            "backspace" => Some("⌫"),
            "delete" => Some("C"),
            _ if is_digit_key(typed) => Some(typed),
            _ => match typed {
                "." => Some("."),
                "+" => Some("+"),
                "-" => Some("−"),
                "*" | "x" | "X" => Some("×"),
                "/" => Some("÷"),
                "%" => Some("%"),
                "c" | "C" => Some("C"),
                _ => None,
            },
        };

        if let Some(action) = action {
            self.press(action);
            cx.notify();
        }
    }
}

impl Render for Calculator {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: [[&'static str; 4]; 5] = [
            ["C", "⌫", "%", "÷"],
            ["7", "8", "9", "×"],
            ["4", "5", "6", "−"],
            ["1", "2", "3", "+"],
            ["±", "0", ".", "="],
        ];

        let display_color = if self.error {
            rgb(0xff453a)
        } else {
            rgb(0xffffff)
        };

        let display_size = if self.display.len() <= 8 {
            52.
        } else if self.display.len() <= 12 {
            40.
        } else {
            30.
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(20.))
            .bg(rgb(0x1c1c1e))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .items_end()
                    .gap(px(6.))
                    .px(px(8.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .text_color(rgb(0x8e8e93))
                            .child(self.history()),
                    )
                    .child(
                        div()
                            .text_size(px(display_size))
                            .font_weight(FontWeight::BOLD)
                            .text_color(display_color)
                            .child(self.display.clone()),
                    ),
            )
            .child(
                div().flex().flex_col().gap(px(12.)).children(rows.into_iter().map(
                    |row| {
                        div()
                            .flex()
                            .gap(px(12.))
                            .children(row.into_iter().map(|label| button(label, cx)))
                    },
                )),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(rgb(0x636366))
                    .child("支持键盘输入：0-9  + - * /  Enter  Esc"),
            )
    }
}

/// Colours for a key: (background, hover/active background, text).
fn key_colors(label: &str) -> (u32, u32, u32) {
    match label {
        "÷" | "×" | "−" | "+" | "=" => (0xff9f0a, 0xffb340, 0xffffff),
        "C" | "⌫" | "%" | "±" => (0x5a5a5e, 0x6c6c70, 0xffffff),
        _ => (0x2c2c2e, 0x3a3a3c, 0xffffff),
    }
}

fn button(label: &'static str, cx: &Context<Calculator>) -> Stateful<Div> {
    let (background, hover, text) = key_colors(label);

    div()
        .id(label)
        .flex()
        .flex_1()
        .h(px(64.))
        .items_center()
        .justify_center()
        .rounded_xl()
        .bg(rgb(background))
        .hover(move |style| style.bg(rgb(hover)))
        .active(move |style| style.bg(rgb(hover)))
        .text_size(px(24.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(text))
        .on_click(cx.listener(move |calculator, _, _, cx| {
            calculator.press(label);
            cx.notify();
        }))
        .child(label)
}

fn is_digit_key(key: &str) -> bool {
    key.len() == 1 && key.as_bytes()[0].is_ascii_digit()
}

/// Format a computed number without trailing zeros or float noise.
fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "Error".to_string();
    }

    if value == 0.0 {
        return "0".to_string();
    }

    let abs = value.abs();
    if abs >= 1e16 || abs < 1e-9 {
        return format!("{value:.6e}");
    }

    let mut text = format!("{value:.10}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }

    if text.is_empty() || text == "-" {
        "0".to_string()
    } else {
        text
    }
}
