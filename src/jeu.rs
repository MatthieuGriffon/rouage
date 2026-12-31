//! L'état du jeu et ses règles. Ici, rien ne parle à la carte graphique.

use std::time::Instant;

pub struct Jeu {
    /// Angle du triangle, en radians.
    pub angle: f32,
    /// Moment de la dernière mise à jour.
    dernier_instant: Instant,
}

impl Jeu {
    pub fn new() -> Self {
        Self {
            angle: 0.0,
            dernier_instant: Instant::now(),
        }
    }

    /// Fait avancer le jeu du temps écoulé depuis l'image précédente.
    pub fn mettre_a_jour(&mut self) {
        let maintenant = Instant::now();
        let delta = (maintenant - self.dernier_instant).as_secs_f32();
        self.dernier_instant = maintenant;

        // 1 radian par seconde, quel que soit le nombre d'images par seconde.
        let vitesse = -1.0;
        self.angle += vitesse * delta;
    }
}