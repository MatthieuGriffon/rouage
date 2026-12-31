//! Tout ce qui parle à la carte graphique.

use std::sync::Arc;
use winit::window::Window;

pub struct Rendu {
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    window: Arc<Window>,
}

impl Rendu {
    /// Prépare la carte graphique pour dessiner dans la fenêtre.
    pub fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

        // La surface : la zone de la fenêtre où l'on dessine.
        let surface = instance
            .create_surface(window.clone())
            .expect("impossible de créer la surface");

        // L'adaptateur : la carte graphique choisie.
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("aucune carte graphique compatible");

        // Le device crée les ressources, la queue envoie les ordres.
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("impossible d'obtenir le device");

        let taille = window.inner_size();
        let config = surface
            .get_default_config(&adapter, taille.width.max(1), taille.height.max(1))
            .expect("surface non supportée");
        surface.configure(&device, &config);

        Self {
            instance,
            surface,
            device,
            queue,
            config,
            window,
        }
    }

    /// Demande à winit de nous faire redessiner.
    pub fn demander_dessin(&self) {
        self.window.request_redraw();
    }

    /// À appeler quand la fenêtre change de taille.
    pub fn redimensionner(&mut self, largeur: u32, hauteur: u32) {
        // Une fenêtre réduite mesure 0 x 0, ce que la surface refuse.
        if largeur > 0 && hauteur > 0 {
            self.config.width = largeur;
            self.config.height = hauteur;
            self.surface.configure(&self.device, &self.config);
            self.demander_dessin();
        }
    }

    /// Dessine une image : pour l'instant, juste une couleur.
    pub fn dessiner(&mut self) {
        use wgpu::CurrentSurfaceTexture as Image;

        let image = match self.surface.get_current_texture() {
            Image::Success(image) | Image::Suboptimal(image) => image,
            Image::Timeout => return self.demander_dessin(),
            Image::Occluded | Image::Validation => return,
            Image::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return self.demander_dessin();
            }
            Image::Lost => {
                self.surface = self
                    .instance
                    .create_surface(self.window.clone())
                    .expect("impossible de recréer la surface");
                self.surface.configure(&self.device, &self.config);
                return self.demander_dessin();
            }
        };

        let vue = image
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // L'encodeur enregistre la liste des ordres pour le GPU.
        let mut encodeur = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        // Une passe de rendu qui ne fait qu'effacer l'écran avec notre couleur.
        // Elle se termine tout de suite, puisqu'on ne la garde pas.
        encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("effacement"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &vue,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.05,
                        g: 0.10,
                        b: 0.20,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        self.queue.submit([encodeur.finish()]);
        self.queue.present(image);
    }
}