// SPDX-License-Identifier: AGPL-3.0-or-later
use super::super::render::{Details, Distance, Quality, Reflections, Shadows};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Shadow,
    Mirror,
    Edges,
    Range,
    Relief,
    Particles,
    Models,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Shadow(Option<Shadows>),
    Mirror(Option<Reflections>),
    Edges(Option<bool>),
    Range(Option<Distance>),
    Relief(Option<bool>),
    Particles(Option<bool>),
    Models(Option<bool>),
}

impl Field {
    pub const ALL: [Self; 7] = [
        Self::Shadow,
        Self::Mirror,
        Self::Edges,
        Self::Range,
        Self::Relief,
        Self::Particles,
        Self::Models,
    ];
    pub fn visible(self, q: Quality) -> bool {
        q == Quality::Ultra
            || matches!(
                self,
                Self::Shadow | Self::Mirror | Self::Edges | Self::Range
            )
    }

    // Tasten, Zeichnen und Trefferflächen verwenden dieselbe Reihenfolge.
    pub fn choices(self) -> &'static [(Choice, &'static str)] {
        use Choice::*;
        match self {
            Self::Shadow => &[
                (Shadow(None), "Profil"),
                (Shadow(Some(Shadows::Off)), "Aus"),
                (Shadow(Some(Shadows::Low)), "Niedrig"),
                (Shadow(Some(Shadows::Medium)), "Mittel"),
                (Shadow(Some(Shadows::High)), "Hoch"),
            ],
            Self::Mirror => &[
                (Mirror(None), "Profil"),
                (Mirror(Some(Reflections::Off)), "Aus"),
                (Mirror(Some(Reflections::Quarter)), "25 %"),
                (Mirror(Some(Reflections::Half)), "50 %"),
                (Mirror(Some(Reflections::Full)), "100 %"),
            ],
            Self::Edges => &[
                (Edges(None), "Profil"),
                (Edges(Some(false)), "Aus"),
                (Edges(Some(true)), "4× MSAA"),
            ],
            Self::Models => &[
                (Models(None), "Profil"),
                (Models(Some(false)), "Aus"),
                (Models(Some(true)), "Ein"),
            ],
            Self::Particles => &[
                (Particles(None), "Profil"),
                (Particles(Some(false)), "Aus"),
                (Particles(Some(true)), "Ein"),
            ],
            Self::Relief => &[
                (Relief(None), "Profil"),
                (Relief(Some(false)), "Aus"),
                (Relief(Some(true)), "Ein"),
            ],
            Self::Range => &[
                (Range(None), "Profil"),
                (Range(Some(Distance::M80)), "80 m"),
                (Range(Some(Distance::M160)), "160 m"),
                (Range(Some(Distance::M240)), "240 m"),
                (Range(Some(Distance::M400)), "400 m"),
            ],
        }
    }

    pub fn selected(self, d: Details) -> Choice {
        match self {
            Self::Shadow => Choice::Shadow(d.shadows),
            Self::Mirror => Choice::Mirror(d.reflections),
            Self::Edges => Choice::Edges(d.msaa),
            Self::Models => Choice::Models(d.models),
            Self::Particles => Choice::Particles(d.particles),
            Self::Relief => Choice::Relief(d.relief),
            Self::Range => Choice::Range(d.distance),
        }
    }

    pub fn enabled(self, dlss: bool) -> bool {
        self != Self::Edges || !dlss
    }
}

impl Choice {
    pub fn field(self) -> Field {
        match self {
            Self::Shadow(_) => Field::Shadow,
            Self::Mirror(_) => Field::Mirror,
            Self::Edges(_) => Field::Edges,
            Self::Models(_) => Field::Models,
            Self::Particles(_) => Field::Particles,
            Self::Relief(_) => Field::Relief,
            Self::Range(_) => Field::Range,
        }
    }

    pub fn index(self) -> usize {
        self.field()
            .choices()
            .iter()
            .position(|&(v, _)| v == self)
            .expect("Option ohne Menüeintrag")
    }

    pub fn apply(self, d: &mut Details) {
        match self {
            Self::Shadow(v) => d.shadows = v,
            Self::Mirror(v) => d.reflections = v,
            Self::Edges(v) => d.msaa = v,
            Self::Models(v) => d.models = v,
            Self::Particles(v) => d.particles = v,
            Self::Relief(v) => d.relief = v,
            Self::Range(v) => d.distance = v,
        }
    }
}
