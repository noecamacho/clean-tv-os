//! Picks the Mazatlán wallpaper by the time of day.
//!
//! The TV's own clock says what time it is; the sunrise and the sunset are Mazatlán's for that date,
//! calculated here (no network, no table).

use super::WallpaperId;
use crate::clock::WallClock;

const LATITUDE: f64 = 23.22;
const LONGITUDE: f64 = -106.42;
/// Mazatlán keeps UTC-7 all year since 2022, in minutes.
const UTC_OFFSET: f64 = -420.0;
/// The sun's center at sunrise and sunset, with the refraction and its radius, in degrees.
const HORIZON: f64 = -0.833;

const MIDDAY: u32 = 11 * 60;
const AFTERNOON: u32 = 15 * 60;

/// Sunrise and sunset in Mazatlán, in minutes after its midnight, on a day given as days since the Unix
/// epoch (the low precision solar position of the Astronomical Almanac, good to about a minute).
fn sunrise_sunset(day: u64) -> (u32, u32) {
    // Days since J2000.0 at Mazatlán's noon (19:00 UTC).
    let n = day as f64 - 10_957.0 + 7.0 / 24.0;
    let mean_longitude = 280.460 + 0.985_647_4 * n;
    let anomaly = (357.528 + 0.985_600_3 * n).to_radians();
    let longitude =
        (mean_longitude + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()).to_radians();
    let tilt = 23.439_f64.to_radians();
    let declination = (tilt.sin() * longitude.sin()).asin();
    let right_ascension = (tilt.cos() * longitude.sin())
        .atan2(longitude.cos())
        .to_degrees();
    // How far the sundial is ahead of the clock, in degrees from -180 to 180.
    let ahead = (mean_longitude - right_ascension + 180.0).rem_euclid(360.0) - 180.0;
    let noon = 720.0 + UTC_OFFSET - 4.0 * (LONGITUDE + ahead);
    let latitude = LATITUDE.to_radians();
    let half_day = 4.0
        * ((HORIZON.to_radians().sin() - latitude.sin() * declination.sin())
            / (latitude.cos() * declination.cos()))
        .acos()
        .to_degrees();
    (
        (noon - half_day).round() as u32,
        (noon + half_day).round() as u32,
    )
}

/// The wallpaper for this moment.
pub(super) fn wallpaper_at(clock: &WallClock) -> WallpaperId {
    let (sunrise, sunset) = sunrise_sunset(clock.local_day());
    let (hour, minute) = clock.hour_minute();
    let now = hour * 60 + minute;
    if now < sunrise - 30 {
        WallpaperId::MztMalecon // night
    } else if now < sunrise + 60 {
        WallpaperId::MztIsla // dawn
    } else if now < MIDDAY {
        WallpaperId::MztFaro // morning
    } else if now < AFTERNOON {
        WallpaperId::MztOlasAltas // midday
    } else if now < sunset - 60 {
        WallpaperId::MztMachado // afternoon
    } else if now < sunset + 30 {
        WallpaperId::MztAtardecer // sunset
    } else {
        WallpaperId::MztMalecon // night
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Days since the epoch.
    const JUN_21_2026: u64 = 20_625;
    const DEC_12_2026: u64 = 20_799;
    const DEC_21_2026: u64 = 20_808;

    fn at(day: u64, hour: u64, minute: u64) -> WallpaperId {
        // The TV's own zone does not matter, only the time it shows: here UTC-6.
        wallpaper_at(&WallClock {
            unix_secs: day * 86_400 + (hour + 6) * 3600 + minute * 60,
            utc_offset_secs: -6 * 3600,
            is_24h: true,
        })
    }

    #[test]
    fn the_sun_rises_and_sets_when_it_does_in_mazatlan() {
        let close = |(rise, set): (u32, u32), expected: (u32, u32)| {
            assert!(
                rise.abs_diff(expected.0) <= 3 && set.abs_diff(expected.1) <= 3,
                "{rise} and {set} against {expected:?}"
            );
        };
        // Worked out by hand from the declination (+-23.44) and the equation of time (-1.8, +1.9 min).
        close(sunrise_sunset(JUN_21_2026), (5 * 60 + 20, 18 * 60 + 54));
        close(sunrise_sunset(DEC_21_2026), (6 * 60 + 43, 17 * 60 + 25));
    }

    #[test]
    fn each_time_of_a_december_day_has_its_photo() {
        // Sunrise 6:38, sunset 17:21.
        for (hour, minute, expected) in [
            (0, 0, WallpaperId::MztMalecon),
            (6, 0, WallpaperId::MztMalecon),
            (6, 15, WallpaperId::MztIsla),
            (7, 30, WallpaperId::MztIsla),
            (7, 45, WallpaperId::MztFaro),
            (10, 59, WallpaperId::MztFaro),
            (11, 0, WallpaperId::MztOlasAltas),
            (14, 59, WallpaperId::MztOlasAltas),
            (15, 0, WallpaperId::MztMachado),
            (16, 15, WallpaperId::MztMachado),
            (16, 30, WallpaperId::MztAtardecer),
            (17, 45, WallpaperId::MztAtardecer),
            (18, 0, WallpaperId::MztMalecon),
            (23, 59, WallpaperId::MztMalecon),
        ] {
            assert_eq!(
                at(DEC_12_2026, hour, minute),
                expected,
                "{hour}:{minute:02}"
            );
        }
    }

    #[test]
    fn the_sunset_follows_the_season() {
        assert_eq!(at(DEC_12_2026, 17, 0), WallpaperId::MztAtardecer);
        assert_eq!(at(JUN_21_2026, 17, 0), WallpaperId::MztMachado);
        assert_eq!(at(JUN_21_2026, 19, 0), WallpaperId::MztAtardecer);
    }

    #[test]
    fn every_day_goes_through_the_six_photos_in_order() {
        for day in DEC_12_2026..DEC_12_2026 + 366 {
            let mut seen = Vec::new();
            for minute in 0..1440 {
                let id = at(day, minute / 60, minute % 60);
                if seen.last() != Some(&id) {
                    seen.push(id);
                }
            }
            assert_eq!(
                seen,
                [
                    WallpaperId::MztMalecon,
                    WallpaperId::MztIsla,
                    WallpaperId::MztFaro,
                    WallpaperId::MztOlasAltas,
                    WallpaperId::MztMachado,
                    WallpaperId::MztAtardecer,
                    WallpaperId::MztMalecon,
                ],
                "day {day}"
            );
        }
    }
}
