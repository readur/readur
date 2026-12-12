//! Server-side bounds on a settings update: each rejected value, and each
//! value the settings UI can produce, which must still be accepted.

use super::Database;
use crate::models::UpdateSettings;

fn validate(update: UpdateSettings) -> anyhow::Result<()> {
    Database::validate_settings_constraints(&update)
}

fn chars(value: &str) -> Option<Option<String>> {
    Some(Some(value.to_string()))
}

fn languages(codes: &[&str]) -> Option<Vec<String>> {
    Some(codes.iter().map(|c| c.to_string()).collect())
}

/// One update per OCR enhancement / quality float field, set to `value`.
fn each_float_field(value: f32) -> Vec<UpdateSettings> {
    let d = UpdateSettings::default;
    vec![
        UpdateSettings {
            ocr_brightness_boost: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_contrast_multiplier: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_sharpening_strength: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_brightness: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_contrast: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_noise: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_sharpness: Some(value),
            ..d()
        },
        UpdateSettings {
            fuzzy_search_threshold: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_min_confidence: Some(value),
            ..d()
        },
        UpdateSettings {
            ocr_upscale_factor: Some(value),
            ..d()
        },
    ]
}

#[test]
fn validate_settings_constraints_rejects_control_characters_in_character_lists() {
    for bad in ["abc\ndebug_file /tmp/x", "abc\rdebug_file /tmp/x"] {
        let whitelist = UpdateSettings {
            ocr_whitelist_chars: chars(bad),
            ..Default::default()
        };
        assert!(validate(whitelist).is_err(), "whitelist {bad:?}");
        let blacklist = UpdateSettings {
            ocr_blacklist_chars: chars(bad),
            ..Default::default()
        };
        assert!(validate(blacklist).is_err(), "blacklist {bad:?}");
    }
}

#[test]
fn validate_settings_constraints_rejects_overlong_character_lists() {
    let long = "a".repeat(257);
    let whitelist = UpdateSettings {
        ocr_whitelist_chars: chars(&long),
        ..Default::default()
    };
    assert!(validate(whitelist).is_err());
    let blacklist = UpdateSettings {
        ocr_blacklist_chars: chars(&long),
        ..Default::default()
    };
    assert!(validate(blacklist).is_err());
    let at_limit = UpdateSettings {
        ocr_whitelist_chars: chars(&"a".repeat(256)),
        ..Default::default()
    };
    assert!(validate(at_limit).is_ok());
}

#[test]
fn validate_settings_constraints_accepts_ordinary_or_cleared_character_lists() {
    let cleared = UpdateSettings {
        ocr_whitelist_chars: Some(None),
        ..Default::default()
    };
    assert!(validate(cleared).is_ok());
    let digits = UpdateSettings {
        ocr_whitelist_chars: chars("0123456789"),
        ..Default::default()
    };
    assert!(validate(digits).is_ok());
}

#[test]
fn validate_settings_constraints_rejects_malformed_language_codes() {
    let traversal = UpdateSettings {
        preferred_languages: languages(&["eng", "../../x"]),
        ..Default::default()
    };
    assert!(validate(traversal).is_err());
    let too_long = "a".repeat(33);
    let overlong = UpdateSettings {
        preferred_languages: languages(&["eng", &too_long]),
        ..Default::default()
    };
    assert!(validate(overlong).is_err());
    let ocr_language = UpdateSettings {
        ocr_language: Some("../x".into()),
        ..Default::default()
    };
    assert!(validate(ocr_language).is_err());
}

#[test]
fn validate_settings_constraints_rejects_a_malformed_primary_language() {
    let primary = UpdateSettings {
        primary_language: Some("../x".into()),
        ..Default::default()
    };
    assert!(validate(primary).is_err());
}

#[test]
fn validate_settings_constraints_accepts_tesseract_language_codes() {
    let update = UpdateSettings {
        preferred_languages: languages(&["eng", "chi_sim", "deu"]),
        ocr_language: Some("eng".into()),
        ..Default::default()
    };
    assert!(validate(update).is_ok());
}

#[test]
fn validate_settings_constraints_rejects_out_of_range_enhancement_values() {
    let d = UpdateSettings::default;
    let out_of_range = [
        UpdateSettings {
            ocr_brightness_boost: Some(100.1),
            ..d()
        },
        UpdateSettings {
            ocr_brightness_boost: Some(-0.1),
            ..d()
        },
        UpdateSettings {
            ocr_contrast_multiplier: Some(0.09),
            ..d()
        },
        UpdateSettings {
            ocr_contrast_multiplier: Some(5.1),
            ..d()
        },
        UpdateSettings {
            ocr_noise_reduction_level: Some(-1),
            ..d()
        },
        UpdateSettings {
            ocr_noise_reduction_level: Some(4),
            ..d()
        },
        UpdateSettings {
            ocr_sharpening_strength: Some(2.1),
            ..d()
        },
        UpdateSettings {
            ocr_adaptive_threshold_window_size: Some(2),
            ..d()
        },
        UpdateSettings {
            ocr_adaptive_threshold_window_size: Some(102),
            ..d()
        },
        UpdateSettings {
            ocr_adaptive_threshold_window_size: Some(4),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_brightness: Some(256.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_contrast: Some(1.1),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_noise: Some(1.1),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_sharpness: Some(1.1),
            ..d()
        },
    ];
    for (i, update) in out_of_range.into_iter().enumerate() {
        assert!(validate(update).is_err(), "case {i} should be rejected");
    }
}

#[test]
fn validate_settings_constraints_rejects_non_finite_floats() {
    for value in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        for (i, update) in each_float_field(value).into_iter().enumerate() {
            assert!(validate(update).is_err(), "field {i} accepted {value}");
        }
    }
}

#[test]
fn validate_settings_constraints_accepts_enhancement_values_at_the_ui_bounds() {
    let d = UpdateSettings::default;
    let at_bounds = [
        UpdateSettings {
            ocr_brightness_boost: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_brightness_boost: Some(100.0),
            ..d()
        },
        UpdateSettings {
            ocr_contrast_multiplier: Some(0.1),
            ..d()
        },
        UpdateSettings {
            ocr_contrast_multiplier: Some(5.0),
            ..d()
        },
        UpdateSettings {
            ocr_noise_reduction_level: Some(0),
            ..d()
        },
        UpdateSettings {
            ocr_noise_reduction_level: Some(3),
            ..d()
        },
        UpdateSettings {
            ocr_sharpening_strength: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_sharpening_strength: Some(2.0),
            ..d()
        },
        UpdateSettings {
            ocr_adaptive_threshold_window_size: Some(3),
            ..d()
        },
        UpdateSettings {
            ocr_adaptive_threshold_window_size: Some(101),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_brightness: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_brightness: Some(255.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_contrast: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_contrast: Some(1.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_noise: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_noise: Some(1.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_sharpness: Some(0.0),
            ..d()
        },
        UpdateSettings {
            ocr_quality_threshold_sharpness: Some(1.0),
            ..d()
        },
    ];
    for (i, update) in at_bounds.into_iter().enumerate() {
        assert!(validate(update).is_ok(), "case {i} should be accepted");
    }
}
