//! Tout ce qui parle à la carte graphique.

use std::sync::Arc;
use winit::window::Window;

pub struct Rendu {
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    tampon: wgpu::Buffer,
    liaison: wgpu::BindGroup,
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

        let pipeline = creer_pipeline(&device, config.format);

        // Le tampon : une petite zone de mémoire du GPU où l'on écrit depuis Rust.
        // 16 octets : angle, proportion, et deux cases vides.
        let tampon = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reglages"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // La liaison : branche le tampon sur la variable du shader.
        let liaison = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("liaison"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: tampon.as_entire_binding(),
            }],
        });

        Self {
            instance,
            surface,
            device,
            queue,
            config,
            pipeline,
            tampon,
            liaison,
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

    /// Dessine une image : le fond, puis le triangle tourné de `angle`.
    pub fn dessiner(&mut self, angle: f32) {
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

        // On envoie au GPU les valeurs de cette image.
        let proportion = self.config.width as f32 / self.config.height as f32;
        let reglages = [angle, proportion, 0.0, 0.0];
        let octets: Vec<u8> = reglages.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.queue.write_buffer(&self.tampon, 0, &octets);

        // L'encodeur enregistre la liste des ordres pour le GPU.
        let mut encodeur = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        // Une passe de rendu : on efface l'écran, puis on dessine.
        let mut passe = encodeur.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("passe principale"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &vue,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.004,
                        g: 0.010,
                        b: 0.033,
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

        passe.set_pipeline(&self.pipeline);
        passe.set_bind_group(0, &self.liaison, &[]);
        passe.draw(0..3, 0..1); // 3 sommets, 1 exemplaire
        drop(passe); // la passe doit être terminée avant finish()

        self.queue.submit([encodeur.finish()]);
        self.queue.present(image);

        // On réclame tout de suite l'image suivante : c'est la boucle.
        self.demander_dessin();
    }
}

/// Le pipeline décrit comment le GPU transforme des sommets en pixels.
fn creer_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("triangle.wgsl"));

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("triangle"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(format.into())],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}