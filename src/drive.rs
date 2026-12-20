// SPDX-License-Identifier: AGPL-3.0-or-later
//! Stadtbusse in der Kartenebene. X zeigt nach Osten, Y nach Süden.
//! Winkel laufen von Norden im Uhrzeigersinn, Entfernungen in Metern.

use glam::Vec2;

// Längsmaße ab der Vorderachse bzw. ab dem Gelenk.
pub const FRONT_OVERHANG: f32 = 2.70;
pub const WHEELBASE: f32 = 5.90;
pub const HITCH: f32 = 7.40;
pub const DRAWBAR: f32 = 4.50;
pub const TRAILER_LENGTH: f32 = 7.90;
pub const HALF_WIDTH: f32 = 1.275;
pub const BELLOWS_HALF: f32 = 0.85;
/// Türmitten. Die ersten beiden beziehen sich auf die Vorderachse, die letzten aufs Gelenk.
pub const DOORS: [f32; 4] = [1.62, -3.80, -2.00, -6.30];

const MAX_STEER: f32 = 43.0_f32.to_radians();
const MAX_BEND: f32 = 60.0_f32.to_radians();
const MAX_LATERAL_ACCEL: f32 = 5.0;
const CURB_CLEARANCE: f32 = 0.10;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BusType {
    #[default]
    Articulated,
    Solo,
}
impl BusType {
    pub fn tail(self) -> f32 {
        match self {
            Self::Articulated => HITCH + TRAILER_LENGTH,
            Self::Solo => 9.30,
        }
    }
    pub fn doors(self) -> &'static [f32] {
        match self {
            Self::Articulated => &DOORS,
            Self::Solo => &[DOORS[0], DOORS[1], -7.70],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Bus {
    pub kind: BusType,
    /// Mittelpunkt der Vorderachse.
    pub pos: Vec2,
    pub heading: f32,
    pub rear_heading: f32,
    /// Geschwindigkeit entlang der Mittelachse in m/s, negativ beim Zurücksetzen.
    pub speed: f32,
    /// Geglätteter Lenkwunsch von -1 (links) bis 1 (rechts).
    pub steer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub rear: bool,
    pub right: bool,
}

fn direction(angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    Vec2::new(sin, -cos)
}

impl Bus {
    pub fn new(pos: Vec2, heading: f32) -> Self {
        Self {
            kind: BusType::default(),
            pos,
            heading,
            rear_heading: heading,
            speed: 0.0,
            steer: 0.0,
        }
    }

    pub fn forward(&self) -> Vec2 {
        direction(self.heading)
    }

    pub fn rear_forward(&self) -> Vec2 {
        direction(self.rear_heading)
    }

    pub fn joint(&self) -> Vec2 {
        self.pos - HITCH * self.forward()
    }

    pub fn rear_axle(&self) -> Vec2 {
        if self.kind == BusType::Solo {
            return self.pos - WHEELBASE * self.forward();
        }
        self.joint() - DRAWBAR * self.rear_forward()
    }

    pub fn front_door(&self) -> Vec2 {
        let forward = self.forward();
        self.pos + DOORS[0] * forward + HALF_WIDTH * forward.perp()
    }

    /// Einschlag der Vorderräder in Radiant. Bei höherem Tempo die Querbeschleunigung begrenzen.
    pub fn steer_angle(&self) -> f32 {
        let limit = (MAX_LATERAL_ACCEL * WHEELBASE).atan2(self.speed * self.speed);
        self.steer * limit.min(MAX_STEER)
    }

    /// Gas und Bremse von 0 bis 1. Die Bremse hat Vorrang, auch im Rückwärtsgang.
    pub fn step(&mut self, dt: f32, throttle: f32, brake: f32, steering: f32, reverse: bool) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let steps = (dt * 120.0).ceil() as u32;
        let h = dt / steps as f32;
        let throttle = throttle.clamp(0.0, 1.0);
        let brake = brake.clamp(0.0, 1.0);
        let steering = steering.clamp(-1.0, 1.0);
        let response = 1.0 - (-5.5 * h).exp();
        let gear = if reverse { -1.0 } else { 1.0 };
        for _ in 0..steps {
            self.steer += (steering - self.steer) * response;
            let old = self.speed;
            let drag = 0.32 + 0.005 * old * old;
            let slowing = if gear * old < 0.0 {
                brake.max(throttle)
            } else {
                brake
            };
            let deceleration = drag + 6.0 * slowing;
            self.speed = old.signum() * (old.abs() - deceleration * h).max(0.0);
            if slowing == 0.0 {
                self.speed = (self.speed + gear * 3.2 * throttle * h).clamp(-3.0, 15.0);
            }
            let distance = 0.5 * (old + self.speed) * h;
            if distance != 0.0 {
                self.roll(distance);
            }
        }
    }

    fn roll(&mut self, distance: f32) {
        // Einspurmodell um die ungelenkte Mittelachse. Der Gelenkpunkt sitzt dahinter
        // und schwenkt beim Einlenken zunächst zur Kurvenaußenseite.
        let turn = distance * self.steer_angle().tan() / WHEELBASE;
        let middle_step = distance * direction(self.heading + 0.5 * turn);
        let next_heading = self.heading + turn;
        let rotation = direction(next_heading) - self.forward();
        if self.kind == BusType::Solo {
            self.pos += middle_step + WHEELBASE * rotation;
            self.heading = next_heading;
            self.rear_heading = next_heading;
            return;
        }
        let hitch_step = middle_step - (HITCH - WHEELBASE) * rotation;

        // Die Nachläuferachse rollt in Richtung ihres mittleren Winkels. Ihre
        // seitliche Verschiebung dort muss null sein, auch beim Rückwärtsfahren.
        let rear = self.rear_forward();
        let rear_turn = 2.0
            * hitch_step
                .dot(rear.perp())
                .atan2(2.0 * DRAWBAR + hitch_step.dot(rear));
        let next_rear = self.rear_heading + rear_turn;
        if (next_heading - next_rear).abs() > MAX_BEND {
            // Knickschutz: stehen bleiben, anstatt den Nachläufer seitlich zu verschieben.
            self.speed = 0.0;
            return;
        }
        self.pos += middle_step + WHEELBASE * rotation;
        self.heading = next_heading;
        self.rear_heading = next_rear;
    }

    pub fn curb_contact(&self, curbs: &[[Vec2; 2]]) -> Option<Contact> {
        self.contact(curbs, HALF_WIDTH - CURB_CLEARANCE)
    }

    pub fn hits(&self, segment: [Vec2; 2]) -> bool {
        self.contact(&[segment], HALF_WIDTH).is_some()
    }

    fn contact(&self, segments: &[[Vec2; 2]], half_width: f32) -> Option<Contact> {
        let solo = self.kind == BusType::Solo;
        let joint = self.joint();
        // Beide Rechtecke überlappen sich am Faltenbalg. So bleibt die Kontur auch
        // bei maximalem Knickwinkel auf der Kurvenaußenseite geschlossen.
        for (rear, axis, start, end) in [
            (
                false,
                self.forward(),
                if solo {
                    HITCH - self.kind.tail()
                } else {
                    -BELLOWS_HALF
                },
                HITCH + FRONT_OVERHANG,
            ),
            (true, self.rear_forward(), -TRAILER_LENGTH, BELLOWS_HALF),
        ] {
            if solo && rear {
                break;
            }
            let centre = joint + axis * (0.5 * (start + end));
            let bounds = Vec2::new(half_width, 0.5 * (end - start));
            let local = |p: Vec2| Vec2::new((p - centre).dot(axis.perp()), (p - centre).dot(axis));
            for &[a, b] in segments {
                if let Some(right) = contact_side(local(a), local(b), bounds) {
                    return Some(Contact { rear, right });
                }
            }
        }
        None
    }
}

/// Schneidet die Strecke mit beiden Achsen des lokalen Rechtecks. Die Mitte
/// des verbleibenden Stücks bestimmt die Seite, auch bei langen Gehsteigkanten.
fn contact_side(a: Vec2, b: Vec2, bounds: Vec2) -> Option<bool> {
    let delta = b - a;
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for i in 0..2 {
        if delta[i].abs() < f32::EPSILON {
            if a[i].abs() > bounds[i] {
                return None;
            }
        } else {
            let t1 = (-bounds[i] - a[i]) / delta[i];
            let t2 = (bounds[i] - a[i]) / delta[i];
            lo = lo.max(t1.min(t2));
            hi = hi.min(t1.max(t2));
            if hi < lo {
                return None;
            }
        }
    }
    Some(a.x + delta.x * (0.5 * (lo + hi)) >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight() -> Bus {
        Bus::new(Vec2::ZERO, 0.0)
    }

    fn near(a: Vec2, b: Vec2) {
        assert!(a.distance(b) < 0.001, "{a:?} != {b:?}");
    }

    #[test]
    fn body_dimensions_and_door_follow_the_map_axes() {
        let bus = straight();
        near(bus.forward(), Vec2::NEG_Y);
        near(bus.joint(), Vec2::new(0.0, 7.4));
        near(bus.rear_axle(), Vec2::new(0.0, 11.9));
        near(bus.front_door(), Vec2::new(1.275, -1.62));
        let bus = Bus::new(Vec2::new(3.0, 5.0), std::f32::consts::FRAC_PI_2);
        near(bus.forward(), Vec2::X);
        near(bus.front_door(), Vec2::new(4.62, 6.275));
        let back = bus.joint() - TRAILER_LENGTH * bus.rear_forward();
        near(
            bus.pos + FRONT_OVERHANG * bus.forward() - back,
            18.0 * Vec2::X,
        );
    }

    #[test]
    fn pedals_brake_to_rest_before_changing_direction() {
        let mut bus = straight();
        bus.step(1.0, 1.0, 0.0, 0.0, false);
        assert!(bus.speed > 2.0 && bus.pos.y < -1.0);
        bus.step(0.1, 1.0, 0.0, 0.0, true);
        assert!(bus.speed > 0.0);
        bus.step(1.0, 0.0, 1.0, 0.0, false);
        assert_eq!(bus.speed, 0.0);
        let stopped = bus.pos;
        bus.step(2.0, 1.0, 0.0, 0.0, true);
        assert!(bus.pos.y > stopped.y && bus.speed < 0.0 && bus.speed >= -3.0);
        bus.step(1.0, 1.0, 1.0, 0.0, true);
        assert_eq!(bus.speed, 0.0);
        assert_eq!(bus.pos.x, 0.0);
        assert_eq!(bus.rear_heading, 0.0);
    }

    #[test]
    fn steering_is_gradual_and_speed_sensitive() {
        let mut bus = straight();
        bus.step(0.05, 0.0, 0.0, 1.0, false);
        let tap = bus.steer;
        assert!(tap > 0.0 && tap < 0.5);
        bus.step(1.0, 0.0, 0.0, 1.0, false);
        assert!(bus.steer > 0.98);
        near(bus.pos, Vec2::ZERO);
        let tight_angle = bus.steer_angle();
        bus.speed = 13.0;
        assert!(bus.steer_angle() < tight_angle * 0.5);
        bus.step(0.2, 0.0, 0.0, 1.0, false);
        assert!(bus.heading > 0.0 && bus.pos.x > 0.0);
        bus.step(1.0, 0.0, 0.0, 0.0, false);
        assert!(bus.steer.abs() < 0.01);
    }

    #[test]
    fn fixed_axles_roll_without_sliding_through_a_left_turn() {
        let mut bus = straight();
        bus.speed = 4.0;
        for i in 0..180 {
            let old = bus;
            bus.step(1.0 / 120.0, 0.0, 0.0, -1.0, false);
            let middle = bus.pos - WHEELBASE * bus.forward();
            let previous = old.pos - WHEELBASE * old.forward();
            let lateral = (bus.forward() + old.forward()).perp() * 0.5;
            assert!((middle - previous).dot(lateral).abs() < 0.00001);
            let lateral = (bus.rear_forward() + old.rear_forward()).perp() * 0.5;
            assert!((bus.rear_axle() - old.rear_axle()).dot(lateral).abs() < 0.00001);
            if i == 10 {
                // Das Gelenk liegt hinter der Mittelachse und schwenkt zunächst nach rechts.
                assert!(bus.joint().x > 0.0 && bus.rear_heading > 0.0);
            }
        }
        assert!(bus.heading < bus.rear_heading && bus.rear_heading < 0.0);
    }

    #[test]
    fn reversing_never_folds_the_bus_and_driving_forward_straightens_it() {
        let mut bus = straight();
        bus.step(8.0, 1.0, 0.0, -1.0, true);
        let bend = (bus.heading - bus.rear_heading).abs();
        assert!(bend > 0.5 && bend <= std::f32::consts::FRAC_PI_3);
        bus.step(6.0, 1.0, 0.0, 0.0, false);
        assert!((bus.heading - bus.rear_heading).abs() < 0.01);
    }

    #[test]
    fn cornering_is_consistent_across_frame_rates() {
        let drive = |hz: u32| {
            let mut bus = straight();
            for _ in 0..3 * hz {
                bus.step(1.0 / hz as f32, 1.0, 0.0, 0.7, false);
            }
            bus
        };
        let slow = drive(30);
        let fast = drive(120);
        near(slow.pos, fast.pos);
        near(slow.rear_axle(), fast.rear_axle());
    }

    #[test]
    fn detects_crossing_segments_points_and_the_kerb_clearance() {
        let bus = straight();
        assert!(bus.hits([Vec2::new(-8.0, -2.6), Vec2::new(8.0, -2.6)]));
        assert!(!bus.hits([Vec2::new(-8.0, -2.8), Vec2::new(8.0, -2.8)]));
        assert!(!bus.hits([Vec2::new(1.0, -3.2), Vec2::new(2.0, -2.2)]));
        assert!(bus.hits([Vec2::new(0.0, 15.29); 2]));
        assert!(!bus.hits([Vec2::new(0.0, 15.31); 2]));
        let docked = [Vec2::new(1.23, -2.0), Vec2::new(1.23, 3.0)];
        assert!(bus.hits(docked));
        assert!(bus.curb_contact(&[docked]).is_none());
    }

    #[test]
    fn reports_the_contact_side_in_each_sections_own_frame() {
        let mut bus = straight();
        bus.rear_heading = -0.8;
        let front = [Vec2::new(-2.2, -1.0), Vec2::new(-1.0, -1.0)];
        assert_eq!(
            bus.curb_contact(&[front]),
            Some(Contact {
                rear: false,
                right: false
            })
        );
        let axle = bus.rear_axle();
        let right = bus.rear_forward().perp();
        let rear = [axle + 2.0 * right, axle + right];
        assert!(bus.hits(rear));
        assert_eq!(
            bus.curb_contact(&[rear]),
            Some(Contact {
                rear: true,
                right: true
            })
        );
        assert!(!bus.hits([Vec2::new(0.0, 14.0); 2]));
    }
}
