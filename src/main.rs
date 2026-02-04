use clap::Parser;
use winit::event_loop::{ControlFlow, EventLoop};

use crate::window::App;

mod primitives;
mod wgpu;
mod window;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = false)]
    rotation: bool,
    #[arg(short, long, default_value_t = false)]
    scaling: bool,
    #[arg(short, long, default_value_t = false)]
    wobble: bool,
}

#[derive(Default, Clone)]
pub struct UserConfig {
    rotation: bool,
    scaling: bool,
    wobble: bool,
}
impl From<&Args> for UserConfig {
    fn from(args: &Args) -> Self {
        Self {
            rotation: args.rotation,
            scaling: args.scaling,
            wobble: args.wobble,
        }
    }
}

fn main() {
    env_logger::init();

    let args = Args::parse();
    let user_config = UserConfig::from(&args);

    pollster::block_on(run(user_config));
}

async fn run(user_config: UserConfig) {
    // Setup the event loop
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    // Create our app state
    let mut app = App::new(user_config);

    event_loop.run_app(&mut app).unwrap();
}
