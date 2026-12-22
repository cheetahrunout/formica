//! The parameters the engine reads, by the names they have in `spec/parameters.toml`. The
//! defaults are held against that file by the test below, so the two cannot part. A sweep or
//! a variant sets them by name before a run; nothing changes them during one. What has no value
//! there yet is not a number here, and what needs it says so and stops.

macro_rules! params {
    ($($name:ident $field:ident = $value:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Params { $(#[doc = stringify!($name)] pub $field: f64,)* }
        impl Default for Params { fn default() -> Params { Params { $($field: $value,)* } } }
        impl Params {
            pub const NAMES: &'static [&'static str] = &[$(stringify!($name)),*];
            pub fn get(&self, name: &str) -> Option<f64> { match name { $(stringify!($name) => Some(self.$field),)* _ => None } }
            /// False if the engine reads no such parameter: a sweep of it would do nothing.
            #[must_use] pub fn set(&mut self, name: &str, value: f64) -> bool { match name { $(stringify!($name) => self.$field = value,)* _ => return false } true }
        }
    };
}
params! {
    SPOIL_BULK spoil_bulk = 1.0;
    SPOIL_REPOSE spoil_repose = 40.0;
    SETTLE_REACH settle_reach = 2.0;
    SETTLE_MAX settle_max = 256.0;
    DROP_RATE_BASE drop_rate_base = 0.025;
    DROP_RATE_PER_PELLET drop_rate_per_pellet = 0.11;
    PICKUP_RATE_PER_PELLET pickup_rate_per_pellet = 0.029;
    PELLET_TOUCH_MAX pellet_touch_max = 26.0;
    ENTRANCE_W entrance_w = 3.0;
    FOUND_CHAMBER_D found_chamber_d = 16.0;
    FOUND_CHAMBER_H found_chamber_h = 6.0;
    FOUND_DEPTH found_depth = 25.0;
    BODY_R body_r = 0.47;
    BODY_LEN body_len = 4.0;
    QUEEN_BODY_R queen_body_r = 1.0;
    QUEEN_GASTER_ALLOW queen_gaster_allow = 0.25;
    QUEEN_BODY_LEN queen_body_len = 9.0;
    SPEED speed = 22.0;
    WANDER wander = 0.34;
    SENS_D sens_d = 4.5;
    SENS_A sens_a = 0.62;
    SLOPE_SLOW_ANGLE slope_slow_angle = 35.0;
    SLOPE_SLOW_K slope_slow_k = 0.33;
    REST_REDRAW rest_redraw = 60.0;
    DAY_SECONDS day_seconds = 3000.0;
    FIELD_RES field_res = 1.0;
    FIELD_EPS field_eps = 0.0003;
    DECAY_PASS decay_pass = 60.0;
    MARK_STRIP_W mark_strip_w = 2.5;
    TRAIL_BASE trail_base = 0.2;
    TRAIL_MAX trail_max = 1.44;
    TRAIL_EVAP trail_evap = 2820.0;
    TRAIL_LOST trail_lost = 0.0032;
    HOME_DEP home_dep = 0.082;
    HOME_MAX home_max = 2000.0;
    HOME_EVAP home_evap = f64::NAN;
    FORAGER_MARK_TAU forager_mark_tau = f64::NAN;
    JUNCTION_MAX junction_max = f64::NAN;
    JUNCTION_MARK_TAU junction_mark_tau = f64::NAN;
    USE_TAU use_tau = 15.0;
    CONTACT_GAP contact_gap = 1.0;
    AHEAD_R ahead_r = 4.0;
    AHEAD_FULL ahead_full = 0.08;
    LOOK_EVERY look_every = 2.0;
    SKY_HEIGHT sky_height = 20.0;
    SKY_OPEN_FRAC sky_open_frac = 0.5;
    JUNCTION_R junction_r = 4.0;
    CHOICE_LEVEL_ANGLE choice_level_angle = 30.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_the_registry() {
        let text = include_str!("../../../spec/parameters.toml");
        for name in Params::NAMES {
            // By its own heading, or by the new name an entry of v1.x was given.
            let entry = text.split("\n[").find(|e| e.starts_with(&format!("{name}]\n")) || e.contains(&format!("\nv2_name = \"{name}\"\n"))).unwrap_or_else(|| panic!("{name} is not in the registry"));
            let ours = Params::default().get(name).unwrap();
            let Some(line) = entry.lines().find(|l| l.starts_with("v2_value")) else { assert!(ours.is_nan(), "{name} has no value in the registry"); continue };
            let value: f64 = line.split('=').nth(1).unwrap().split('#').next().unwrap().trim().parse().unwrap_or_else(|_| panic!("{name}: {line}"));
            assert_eq!(ours, value, "{name}");
        }
        assert!(!Params::default().set("NO_SUCH", 1.0));
    }
}
