// No console window on Windows.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod clicks;
mod draw;
mod ui;
mod update;

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Theme, Window, WindowId};

use draw::{Canvas, Fonts};
use ui::{Button, Ui};
use update::Updater;

const SIZE: (f32, f32) = (300.0, 300.0);
const MIN_SIZE: (f32, f32) = (280.0, 240.0);

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

struct App {
    view: Option<(Rc<Window>, Surface)>,
    fonts: Fonts,
    ui: Ui,
    /// Mouse position in logical pixels, while it's over the window.
    mouse: Option<(f32, f32)>,
    updater: Option<Updater>,
}

impl App {
    fn target(&self) -> Option<ui::Target> {
        let (window, _) = self.view.as_ref()?;
        let size = window.inner_size().to_logical::<f32>(window.scale_factor());
        self.ui.target(self.mouse?, size.width, size.height)
    }

    fn redraw(&self) {
        if let Some((window, _)) = &self.view {
            window.request_redraw();
        }
    }

    fn update_hover(&mut self) {
        let hover = self.target();
        if hover != self.ui.hover {
            self.ui.hover = hover;
            self.redraw();
        }
    }

    fn draw(&mut self) {
        let Some((window, surface)) = &mut self.view else { return };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        if surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut pixels) = surface.buffer_mut() else { return };
        let mut canvas = Canvas {
            pixels: &mut pixels,
            width: size.width as usize,
            height: size.height as usize,
            scale: window.scale_factor() as f32,
            fonts: &self.fonts,
        };
        self.ui.draw(&mut canvas, Instant::now());
        window.pre_present_notify();
        let _ = pixels.present();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Click Speed Test")
            .with_theme(Some(Theme::Dark))
            .with_inner_size(LogicalSize::new(SIZE.0, SIZE.1))
            .with_min_inner_size(LogicalSize::new(MIN_SIZE.0, MIN_SIZE.1));
        // Ties the window to cps-tester.desktop, for its icon.
        #[cfg(target_os = "linux")]
        let attrs = {
            use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
            let attrs = WindowAttributesExtWayland::with_name(attrs, "cps-tester", "cps-tester");
            WindowAttributesExtX11::with_name(attrs, "cps-tester", "cps-tester")
        };
        // The icon build.rs puts in the exe.
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::IconExtWindows;
            attrs.with_window_icon(winit::window::Icon::from_resource(1, None).ok())
        };
        let window = Rc::new(event_loop.create_window(attrs).expect("couldn't open a window"));
        let context = softbuffer::Context::new(window.clone()).expect("couldn't draw to the window");
        let surface = Surface::new(&context, window.clone()).expect("couldn't draw to the window");
        self.view = Some((window, surface));
        self.redraw();
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.ui.timed.tick(Instant::now());
            self.redraw();
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) {
        self.ui.update_ready = true;
        self.update_hover();
        self.redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                let Some((window, _)) = &self.view else { return };
                let p = position.to_logical::<f32>(window.scale_factor());
                self.mouse = Some((p.x, p.y));
                self.update_hover();
            }
            WindowEvent::CursorLeft { .. } => {
                self.mouse = None;
                self.update_hover();
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
                let button = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    _ => return,
                };
                let target = self.target();
                if target == Some(ui::Target::Update) && button == Button::Left {
                    if self.updater.as_ref().is_some_and(Updater::install) {
                        return event_loop.exit();
                    }
                    self.ui.update_ready = false;
                }
                self.ui.press(target, button, Instant::now());
                self.ui.hover = self.target();
                self.redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Sleep unless a run is going.
        let wake = self.ui.wake_at(Instant::now());
        event_loop.set_control_flow(wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

fn main() {
    let updater = Updater::new();
    if updater.as_ref().is_some_and(Updater::install) {
        return;
    }
    let event_loop = EventLoop::<()>::with_user_event().build().expect("couldn't start");
    if let Some(updater) = updater.clone() {
        let proxy = event_loop.create_proxy();
        update::start(updater, move || {
            let _ = proxy.send_event(());
        });
    }
    let mut app = App { view: None, fonts: Fonts::load(), ui: Ui::new(), mouse: None, updater };
    event_loop.run_app(&mut app).expect("the window closed unexpectedly");
}
