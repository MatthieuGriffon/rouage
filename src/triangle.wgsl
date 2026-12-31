// Ce qui sort du vertex shader et entre dans le fragment shader.
struct Sortie {
    @builtin(position) position: vec4f,
    @location(0) couleur: vec3f,
}

// Les valeurs envoyées par Rust à chaque image.
struct Reglages {
    angle: f32,
    proportion: f32, // largeur / hauteur de la fenêtre
    vide: vec2f,
}

@group(0) @binding(0) var<uniform> reglages: Reglages;

// Vertex shader : appelé une fois par sommet.
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> Sortie {
    // x et y vont de -1 à 1, le point (0, 0) est au centre.
    var positions = array<vec2f, 3>(
        vec2f(0.0, 0.6),
        vec2f(-0.6, -0.6),
        vec2f(0.6, -0.6),
    );
    var couleurs = array<vec3f, 3>(
        vec3f(1.0, 0.0, 0.0),
        vec3f(0.0, 1.0, 0.0),
        vec3f(0.0, 0.0, 1.0),
    );

    // Rotation du sommet autour du centre.
    let c = cos(reglages.angle);
    let s = sin(reglages.angle);
    let p = positions[i];
    let tourne = vec2f(p.x * c - p.y * s, p.x * s + p.y * c);

    var sortie: Sortie;
    // Diviser x par la proportion évite que le triangle s'étire.
    sortie.position = vec4f(tourne.x / reglages.proportion, tourne.y, 0.0, 1.0);
    sortie.couleur = couleurs[i];
    return sortie;
}

// Fragment shader : appelé pour chaque pixel couvert par le triangle.
@fragment
fn fs_main(entree: Sortie) -> @location(0) vec4f {
    return vec4f(entree.couleur, 1.0);
}