mod rendu;

use std::sync::Arc;

use rendu::Rendu;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

#[derive(Default)]
struct App {
    rendu: Option<Rendu>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.rendu.is_none() {
            let attributs = Window::default_attributes().with_title("Rouage");
            let window = event_loop
                .create_window(attributs)
                .expect("impossible de créer la fenêtre");
            let rendu = Rendu::new(Arc::new(window));
            rendu.demander_dessin();
            self.rendu = Some(rendu);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Tant que le rendu n'existe pas, il n'y a rien à faire.
        let Some(rendu) = self.rendu.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::KeyboardInput { event: touche, .. } => {
                let est_echap = touche.physical_key == PhysicalKey::Code(KeyCode::Escape);
                if est_echap && touche.state.is_pressed() {
                    event_loop.exit();
                }
            }

            WindowEvent::Resized(taille) => rendu.redimensionner(taille.width, taille.height),

            // La fenêtre redevient visible : on redessine.
            WindowEvent::Occluded(false) => rendu.demander_dessin(),

            WindowEvent::RedrawRequested => rendu.dessiner(),

            _ => {}
        }
    }
}

fn main() -> Result<(), winit::error::EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut app = App::default();
    event_loop.run_app(&mut app)
}