use std::{sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{UserConfig, wgpu::WgpuState};

#[derive(Default)]
pub struct App<'a> {
    state: Option<WgpuState<'a>>,
    window: Option<Arc<Window>>,
    last_frame: Option<Instant>,
    user_config: UserConfig,

    frame_count: u32,
    total_time: f32,
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = event_loop
                .create_window(Window::default_attributes().with_title("Rainbow Triangle"))
                .expect("Unable to create window");
            let window = Arc::new(window);

            self.window = Some(window.clone());

            let wgpu_state =
                pollster::block_on(WgpuState::new(window.clone(), self.user_config.clone()));
            self.state = Some(wgpu_state);

            self.last_frame = Some(Instant::now());

            println!("Window created.");

            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                println!("Close requested, exiting.");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                let dt = self.get_time_delta();
                if self.total_time >= 1.0 {
                    if let Some(window) = &self.window {
                        // Update the title
                        window.set_title(&format!("Rainbow Triangle | FPS: {}", self.frame_count));
                    }

                    // Reset
                    self.frame_count = 0;
                    self.total_time -= 1.0;
                }

                if let Some(state) = &mut self.state {
                    state.update(dt);
                    match state.render() {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                        Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                        Err(e) => eprintln!("{:?}", e),
                    }
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(physical_size) => {
                if let Some(state) = &mut self.state {
                    state.resize(physical_size);
                }
            }
            _ => {}
        }
    }
}

impl App<'_> {
    pub fn new(user_config: UserConfig) -> Self {
        Self {
            user_config,
            ..Default::default()
        }
    }

    fn get_time_delta(&mut self) -> f32 {
        let now = Instant::now();
        let dt = if let Some(last) = self.last_frame {
            now.duration_since(last).as_secs_f32()
        } else {
            0.0
        };

        self.last_frame = Some(now);
        self.frame_count += 1;
        self.total_time += dt;

        dt
    }
}
